mod builder;
mod detector;
mod healer;
mod installer;

use anyhow::Result;
use builder::{AppBuilder, BuilderConfig};
use clap::{Parser, ValueEnum};
use colored::*;
use detector::SystemSpecs;
use dialoguer::{theme::ColorfulTheme, Confirm, Input, Select};
use std::env;
use std::path::PathBuf;

#[derive(Copy, Clone, PartialEq, Eq, ValueEnum, Debug)]
enum BuilderChoice {
    Bolt,
    Openhands,
}

impl From<BuilderChoice> for AppBuilder {
    fn from(choice: BuilderChoice) -> Self {
        match choice {
            BuilderChoice::Bolt => AppBuilder::BoltDiy,
            BuilderChoice::Openhands => AppBuilder::OpenHands,
        }
    }
}

/// Automated CLI tool to set up Local AI App Builders and Ollama on Linux
#[derive(Parser, Debug)]
#[command(name = "ai-builder-setup", version, about, long_about = None)]
struct Cli {
    /// Run non-interactively using recommended defaults for your hardware
    #[arg(short, long)]
    auto: bool,

    /// Choose which AI App Builder to deploy
    #[arg(short, long, value_enum)]
    builder: Option<BuilderChoice>,

    /// Specify the Ollama model tag to pull (e.g., qwen2.5-coder:7b)
    #[arg(short, long)]
    model: Option<String>,

    /// Custom installation directory (defaults to ~/local-ai-builder)
    #[arg(short, long)]
    dir: Option<PathBuf>,

    /// Skip pulling the Ollama LLM model
    #[arg(long)]
    skip_model: bool,

    /// Keep package manager and Docker build caches after setup
    #[arg(long)]
    no_clean: bool,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    println!(
        "\n{}\n",
        "=== Local AI App Builder Auto-Setup ===".cyan().bold()
    );

    // 1. Audit OS, RAM, CPU, and GPU hardware
    let specs = SystemSpecs::gather();
    specs.display_summary();

    // 2. Determine target AI App Builder
    let selected_builder = match cli.builder {
        Some(choice) => AppBuilder::from(choice),
        None if cli.auto => AppBuilder::BoltDiy,
        None => {
            let options = vec![
                "Bolt.diy (Full-stack Web App Builder in browser)",
                "OpenHands (Autonomous AI Software Engineer Agent)",
            ];
            let selection = Select::with_theme(&ColorfulTheme::default())
                .with_prompt("Select the AI App Builder to install")
                .items(&options)
                .default(0)
                .interact()?;

            if selection == 0 {
                AppBuilder::BoltDiy
            } else {
                AppBuilder::OpenHands
            }
        }
    };

    // 3. Determine local LLM model based on hardware recommendations
    let recommended = specs.recommended_models();
    let selected_model = match cli.model {
        Some(m) => m,
        None if cli.auto => recommended[0].0.to_string(),
        None => {
            let labels: Vec<String> = recommended
                .iter()
                .map(|(tag, desc)| format!("{} — {}", tag, desc))
                .collect();

            let selection = Select::with_theme(&ColorfulTheme::default())
                .with_prompt("Select a local coding model for Ollama")
                .items(&labels)
                .default(0)
                .interact()?;

            recommended[selection].0.to_string()
        }
    };

    // 4. Determine target installation directory
    let default_dir = PathBuf::from(env::var("HOME").unwrap_or_else(|_| ".".to_string()))
        .join("local-ai-builder");

    let install_dir = match cli.dir {
        Some(path) => path,
        None if cli.auto => default_dir,
        None => {
            let input: String = Input::with_theme(&ColorfulTheme::default())
                .with_prompt("Installation directory")
                .default(default_dir.to_string_lossy().to_string())
                .interact_text()?;
            PathBuf::from(input)
        }
    };

    // 5. Final confirmation before modifying the system
    if !cli.auto {
        println!("\n{}", "--- Setup Summary ---".cyan().bold());
        println!("Builder   : {}", selected_builder.name().green());
        println!("LLM Model : {}", selected_model.green());
        println!("Directory : {}\n", install_dir.display().to_string().green());

        let confirmed = Confirm::with_theme(&ColorfulTheme::default())
            .with_prompt("Proceed with installation?")
            .default(true)
            .interact()?;

        if !confirmed {
            println!("{}", "Setup cancelled by user.".yellow());
            return Ok(());
        }
    }

    // 6. Auto-heal shell (Fish/Zsh/Bash), terminal (Kitty/Alacritty), and legacy configs
    healer::run_auto_heal(&specs.distro, &install_dir)?;

    // 7. Execute system dependency installation (pacman / apt / dnf, Docker, Ollama)
    installer::install_system_dependencies(&specs.distro)?;
    installer::setup_docker()?;
    installer::setup_ollama()?;

    // 8. Clone repository, configure .env, and launch Docker containers
    let config = BuilderConfig {
        builder: selected_builder,
        install_dir,
        model_tag: selected_model.clone(),
    };
    builder::deploy_builder(&config)?;

    // 9. Pull selected Ollama model
    if !cli.skip_model {
        installer::pull_ollama_model(&selected_model)?;
    }

    // 10. Clean up unnecessary installation & build caches
    if !cli.no_clean {
        healer::cleanup_caches(&specs.distro, &config.install_dir)?;
    }

    println!(
        "\n{}\nAccess your AI App Builder at: {}\n",
        "=== Setup Complete! ===".green().bold(),
        config.builder.default_url().cyan().underline()
    );

    Ok(())
}