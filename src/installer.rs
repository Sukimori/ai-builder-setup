use crate::detector::Distro;
use anyhow::{bail, Context, Result};
use colored::*;
use indicatif::{ProgressBar, ProgressStyle};
use std::env;
use std::process::{Command, Stdio};
use std::time::Duration;
use which::which;

/// Runs a system command and returns an error if it exits with a non-zero status.
fn run_command(program: &str, args: &[&str]) -> Result<()> {
    let status = Command::new(program)
        .args(args)
        .status()
        .with_context(|| format!("Failed to execute command: {} {:?}", program, args))?;

    if !status.success() {
        bail!(
            "Command failed with exit code {:?}: {} {:?}",
            status.code(),
            program,
            args
        );
    }
    Ok(())
}

/// Creates a terminal spinner for long-running background operations.
fn create_spinner(message: &str) -> ProgressBar {
    let pb = ProgressBar::new_spinner();
    pb.set_style(
        ProgressStyle::default_spinner()
            .tick_chars("⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏ ")
            .template("{spinner:.cyan} {msg}")
            .unwrap(),
    );
    pb.set_message(message.to_string());
    pb.enable_steady_tick(Duration::from_millis(80));
    pb
}

/// Installs base packages (git, docker, docker-compose, curl) based on the detected Linux distro.
pub fn install_system_dependencies(distro: &Distro) -> Result<()> {
    println!("{}", "[1/3] Checking and installing system dependencies...".blue().bold());

    // Skip package manager if git, docker, and curl are already available
    if which("git").is_ok() && which("docker").is_ok() && which("curl").is_ok() {
        println!("  {} Core dependencies (git, docker, curl) are already installed.", "✔".green());
        return Ok(());
    }

    match distro {
        Distro::Arch => {
            println!("  {} Running pacman to install dependencies...", "→".cyan());
            run_command(
                "sudo",
                &[
                    "pacman",
                    "-S",
                    "--needed",
                    "--noconfirm",
                    "git",
                    "docker",
                    "docker-compose",
                    "curl",
                ],
            )?;
        }
        Distro::Debian => {
            println!("  {} Updating apt repositories and installing dependencies...", "→".cyan());
            run_command("sudo", &["apt-get", "update"])?;
            run_command(
                "sudo",
                &[
                    "apt-get",
                    "install",
                    "-y",
                    "git",
                    "docker.io",
                    "docker-compose",
                    "curl",
                ],
            )?;
        }
        Distro::Fedora => {
            println!("  {} Running dnf to install dependencies...", "→".cyan());
            run_command(
                "sudo",
                &[
                    "dnf",
                    "install",
                    "-y",
                    "git",
                    "docker",
                    "docker-compose",
                    "curl",
                ],
            )?;
        }
        Distro::Unknown(name) => {
            println!(
                "  {} Unsupported distro '{}'. Please ensure git, docker, docker-compose, and curl are installed manually.",
                "!".yellow(),
                name
            );
        }
    }

    println!("  {} System dependencies ready.", "✔".green());
    Ok(())
}

/// Enables and starts the Docker service and adds the current user to the `docker` group.
pub fn setup_docker() -> Result<()> {
    println!("{}", "[2/3] Configuring Docker service...".blue().bold());

    if which("docker").is_err() {
        bail!("Docker binary not found in PATH. Please install Docker before continuing.");
    }

    // Enable and start the systemd service
    run_command("sudo", &["systemctl", "enable", "--now", "docker"])?;

    // Add current user to the `docker` group to avoid needing sudo for containers
    if let Ok(user) = env::var("USER") {
        let _ = Command::new("sudo")
            .args(["usermod", "-aG", "docker", &user])
            .status();
        println!(
            "  {} Added user '{}' to the docker group (re-login required for rootless access).",
            "✔".green(),
            user
        );
    }

    println!("  {} Docker daemon is active.", "✔".green());
    Ok(())
}

/// Installs Ollama via the official install script if not already present, then starts its service.
pub fn setup_ollama() -> Result<()> {
    println!("{}", "[3/3] Setting up Ollama local LLM runtime...".blue().bold());

    if which("ollama").is_ok() {
        println!("  {} Ollama is already installed.", "✔".green());
    } else {
        let spinner = create_spinner("Downloading and installing Ollama...");
        let status = Command::new("sh")
            .arg("-c")
            .arg("curl -fsSL https://ollama.com/install.sh | sh")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .context("Failed to run Ollama installation script")?;

        spinner.finish_and_clear();

        if !status.success() {
            bail!("Ollama installation script failed.");
        }
        println!("  {} Ollama installed successfully.", "✔".green());
    }

    // Ensure the Ollama systemd service is running if available
    let _ = Command::new("sudo")
        .args(["systemctl", "enable", "--now", "ollama"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();

    Ok(())
}

/// Pulls the selected coding LLM model using the Ollama CLI.
pub fn pull_ollama_model(model_tag: &str) -> Result<()> {
    println!(
        "\n{} Pulling local model '{}' (this may take a few minutes)...",
        "→".cyan().bold(),
        model_tag.yellow()
    );

    // Inherit stdio so the user sees Ollama's native download progress bar
    run_command("ollama", &["pull", model_tag])?;

    println!("  {} Model '{}' is ready to use.", "✔".green(), model_tag);
    Ok(())
}