use crate::detector::Distro;
use anyhow::{Context, Result};
use colored::*;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Runs pre-flight checks and automatically fixes common shell, terminal, and legacy config issues.
pub fn run_auto_heal(distro: &Distro, install_dir: &Path) -> Result<()> {
    println!("{}", "--- Running Auto-Heal & Environment Check ---".cyan().bold());

    heal_shell_path()?;
    heal_terminal_compatibility();
    heal_stale_docker_locks()?;
    heal_legacy_configs(install_dir)?;
    heal_package_manager_locks(distro)?;

    println!("  {} Environment verified and healthy.\n", "✔".green());
    Ok(())
}

/// 1. Ensures ~/.local/bin and /usr/local/bin are registered in Fish, Zsh, or Bash configs
/// so binaries like `ollama` or `ai-builder-setup` are always found regardless of shell.
fn heal_shell_path() -> Result<()> {
    let shell = env::var("SHELL").unwrap_or_default();
    let home = match env::var("HOME") {
        Ok(h) => PathBuf::from(h),
        Err(_) => return Ok(()),
    };

    if shell.contains("fish") {
        let fish_config = home.join(".config/fish/config.fish");
        if let Some(parent) = fish_config.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let content = fs::read_to_string(&fish_config).unwrap_or_default();
        if !content.contains(".local/bin") {
            let addition = "\n# Added by ai-builder-setup auto-healer\nfish_add_path -g ~/.local/bin /usr/local/bin\n";
            fs::write(&fish_config, format!("{}{}", content, addition))
                .context("Failed to update Fish shell PATH")?;
            println!("  {} Fixed PATH configuration for Fish shell.", "✔".green());
        }
    } else if shell.contains("zsh") {
        let zshrc = home.join(".zshrc");
        let content = fs::read_to_string(&zshrc).unwrap_or_default();
        if !content.contains(".local/bin") {
            let addition = "\n# Added by ai-builder-setup auto-healer\nexport PATH=\"$HOME/.local/bin:/usr/local/bin:$PATH\"\n";
            fs::write(&zshrc, format!("{}{}", content, addition))
                .context("Failed to update Zsh PATH")?;
            println!("  {} Fixed PATH configuration for Zsh.", "✔".green());
        }
    } else {
        let bashrc = home.join(".bashrc");
        let content = fs::read_to_string(&bashrc).unwrap_or_default();
        if !content.contains(".local/bin") {
            let addition = "\n# Added by ai-builder-setup auto-healer\nexport PATH=\"$HOME/.local/bin:/usr/local/bin:$PATH\"\n";
            fs::write(&bashrc, format!("{}{}", content, addition))
                .context("Failed to update Bash PATH")?;
            println!("  {} Fixed PATH configuration for Bash.", "✔".green());
        }
    }

    Ok(())
}

/// 2. Fixes TERM variable issues in modern terminals like Kitty, Alacritty, or WezTerm
/// where `xterm-kitty` can break SSH, Docker, or legacy CLI rendering.
fn heal_terminal_compatibility() {
    let term = env::var("TERM").unwrap_or_default();
    if term.contains("kitty") || term.contains("alacritty") || term.contains("wezterm") {
        // Fallback to xterm-256color for child subprocesses so Docker/TUI prompts never crash
        env::set_var("TERM", "xterm-256color");
        println!(
            "  {} Normalized terminal type ({} -> xterm-256color) for compatibility.",
            "✔".green(),
            term
        );
    }
}

/// 3. Removes stale package manager lock files if no active process is holding them.
fn heal_package_manager_locks(distro: &Distro) -> Result<()> {
    match distro {
        Distro::Arch => {
            let lock_path = Path::new("/var/lib/pacman/db.lck");
            if lock_path.exists() && !is_process_running("pacman") {
                println!(
                    "  {} Stale pacman lock detected (/var/lib/pacman/db.lck). Removing...",
                    "!".yellow()
                );
                let _ = Command::new("sudo")
                    .args(["rm", "-f", "/var/lib/pacman/db.lck"])
                    .status();
            }
        }
        Distro::Debian => {
            let lock_path = Path::new("/var/lib/dpkg/lock-frontend");
            if lock_path.exists() && !is_process_running("apt") && !is_process_running("dpkg") {
                println!(
                    "  {} Stale dpkg/apt lock detected. Reconfiguring packages...",
                    "!".yellow()
                );
                let _ = Command::new("sudo")
                    .args(["dpkg", "--configure", "-a"])
                    .status();
            }
        }
        _ => {}
    }
    Ok(())
}

/// 4. Cleans up obsolete or conflicting Docker containers from older versions.
fn heal_stale_docker_locks() -> Result<()> {
    // Check if an old stopped/broken container named `openhands-app` blocks a fresh start
    if let Ok(output) = Command::new("docker")
        .args(["ps", "-a", "--filter", "name=openhands-app", "--format", "{{.Status}}"])
        .output()
    {
        let status = String::from_utf8_lossy(&output.stdout);
        if status.contains("Exited") || status.contains("Dead") {
            println!("  {} Removing crashed legacy container 'openhands-app'...", "!".yellow());
            let _ = Command::new("docker")
                .args(["rm", "-f", "openhands-app"])
                .status();
        }
    }
    Ok(())
}

/// 5. Migrates or cleans outdated `.env` variables from older Bolt.diy releases.
fn heal_legacy_configs(install_dir: &Path) -> Result<()> {
    let bolt_env = install_dir.join("bolt.diy/.env");
    if bolt_env.exists() {
        let content = fs::read_to_string(&bolt_env).unwrap_or_default();
        // Legacy Bolt versions used VITE_OLLAMA_API_BASE_URL which is now deprecated
        if content.contains("VITE_OLLAMA_API_BASE_URL") {
            println!(
                "  {} Migrating deprecated Bolt.diy .env keys to current format...",
                "!".yellow()
            );
            let updated = content.replace("VITE_OLLAMA_API_BASE_URL", "OLLAMA_API_BASE_URL");
            fs::write(&bolt_env, updated).context("Failed to migrate legacy .env file")?;
        }
    }
    Ok(())
}

/// Helper to check if a system process is currently active using `pgrep`.
fn is_process_running(process_name: &str) -> bool {
    Command::new("pgrep")
        .arg("-x")
        .arg(process_name)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// Cleans up unnecessary package manager caches, dangling Docker images, and temp build files
/// after installation finishes to reclaim disk space.
pub fn cleanup_caches(distro: &Distro, install_dir: &Path) -> Result<()> {
    println!("\n{}", "--- Cleaning Up Unnecessary Caches ---".cyan().bold());

    // 1. Clean package manager cache based on Linux distro
    match distro {
        Distro::Arch => {
            println!("  {} Cleaning uninstalled pacman package cache...", "→".cyan());
            // Keep installed versions, remove cached uninstalled packages
            let _ = Command::new("sudo")
                .args(["pacman", "-Sc", "--noconfirm"])
                .status();
        }
        Distro::Debian => {
            println!("  {} Cleaning apt archive cache and unused dependencies...", "→".cyan());
            let _ = Command::new("sudo")
                .args(["apt-get", "autoremove", "-y"])
                .status();
            let _ = Command::new("sudo")
                .args(["apt-get", "clean"])
                .status();
        }
        Distro::Fedora => {
            println!("  {} Cleaning dnf metadata and package cache...", "→".cyan());
            let _ = Command::new("sudo")
                .args(["dnf", "clean", "all"])
                .status();
        }
        Distro::Unknown(_) => {}
    }

    // 2. Prune dangling Docker build cache & unused layers (keeps active containers/images intact)
    println!("  {} Pruning dangling Docker build caches...", "→".cyan());
    let _ = Command::new("sudo")
        .args(["docker", "builder", "prune", "-f"])
        .status();
    let _ = Command::new("sudo")
        .args(["docker", "image", "prune", "-f"])
        .status();

    // 3. Remove temporary pnpm/npm/vite cache folders inside Bolt.diy if present
    let bolt_cache_dirs = [
        install_dir.join("bolt.diy/.vite"),
        install_dir.join("bolt.diy/node_modules/.cache"),
    ];
    for cache_dir in &bolt_cache_dirs {
        if cache_dir.exists() {
            let _ = fs::remove_dir_all(cache_dir);
        }
    }

    println!("  {} Disk cleanup complete.\n", "✔".green());
    Ok(())
}