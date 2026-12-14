use anyhow::{bail, Context, Result};
use colored::*;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppBuilder {
    BoltDiy,
    OpenHands,
}

impl AppBuilder {
    pub fn name(&self) -> &'static str {
        match self {
            AppBuilder::BoltDiy => "Bolt.diy",
            AppBuilder::OpenHands => "OpenHands",
        }
    }

    pub fn default_url(&self) -> &'static str {
        match self {
            AppBuilder::BoltDiy => "http://localhost:5173",
            AppBuilder::OpenHands => "http://localhost:3000",
        }
    }
}

pub struct BuilderConfig {
    pub builder: AppBuilder,
    pub install_dir: PathBuf,
    pub model_tag: String,
}

/// Clones, configures environment variables, and launches the chosen AI App Builder.
pub fn deploy_builder(config: &BuilderConfig) -> Result<()> {
    println!(
        "\n{} Deploying {}...",
        "→".cyan().bold(),
        config.builder.name().green()
    );

    fs::create_dir_all(&config.install_dir)
        .with_context(|| format!("Failed to create directory {:?}", config.install_dir))?;

    match config.builder {
        AppBuilder::BoltDiy => deploy_bolt_diy(config),
        AppBuilder::OpenHands => deploy_openhands(config),
    }
}

fn deploy_bolt_diy(config: &BuilderConfig) -> Result<()> {
    let repo_dir = config.install_dir.join("bolt.diy");

    if !repo_dir.exists() {
        println!("  {} Cloning Bolt.diy repository...", "→".cyan());
        let status = Command::new("git")
            .args([
                "clone",
                "-b",
                "stable",
                "https://github.com/stackblitz-labs/bolt.diy.git",
                repo_dir.to_str().unwrap(),
            ])
            .status()
            .context("Failed to execute git clone")?;

        if !status.success() {
            bail!("Failed to clone Bolt.diy repository.");
        }
    } else {
        println!(
            "  {} Bolt.diy directory already exists, skipping clone.",
            "✔".green()
        );
    }

    // Write .env pointing to host Ollama instance
    let env_path = repo_dir.join(".env");
    let env_content = "OLLAMA_API_BASE_URL=http://host.docker.internal:11434\nDEFAULT_NUM_CTX=32768\nVITE_LOG_LEVEL=info\n";
    fs::write(&env_path, env_content).context("Failed to write .env file for Bolt.diy")?;
    println!(
        "  {} Configured .env for local Ollama connection.",
        "✔".green()
    );

    // Launch via Docker Compose
    println!(
        "  {} Building and starting Bolt.diy containers...",
        "→".cyan()
    );
    let status = Command::new("sudo")
        .current_dir(&repo_dir)
        .args([
            "docker",
            "compose",
            "--profile",
            "default",
            "up",
            "-d",
            "--build",
        ])
        .status()
        .context("Failed to start Docker Compose for Bolt.diy")?;

    if !status.success() {
        bail!("Docker Compose failed to launch Bolt.diy.");
    }

    println!("  {} Bolt.diy container is running.", "✔".green());
    Ok(())
}

fn deploy_openhands(config: &BuilderConfig) -> Result<()> {
    let workspace_dir = config.install_dir.join("openhands-workspace");
    fs::create_dir_all(&workspace_dir)?;

    println!("  {} Starting OpenHands container...", "→".cyan());
    let status = Command::new("sudo")
        .args([
            "docker",
            "run",
            "-d",
            "--rm",
            "--name",
            "openhands-app",
            "-e",
            "SANDBOX_RUNTIME_CONTAINER_IMAGE=docker.all-hands.dev/all-hands-ai/runtime:0.14-nikolaik",
            "-e",
            &format!("LLM_MODEL=ollama/{}", config.model_tag),
            "-e",
            "LLM_BASE_URL=http://host.docker.internal:11434",
            "-v",
            "/var/run/docker.sock:/var/run/docker.sock",
            "-v",
            &format!("{}:/opt/workspace_base", workspace_dir.display()),
            "-p",
            "3000:3000",
            "--add-host",
            "host.docker.internal:host-gateway",
            "docker.all-hands.dev/all-hands-ai/openhands:0.14",
        ])
        .status()
        .context("Failed to launch OpenHands Docker container")?;

    if !status.success() {
        bail!("Failed to start OpenHands container.");
    }

    println!("  {} OpenHands container is running.", "✔".green());
    Ok(())
}