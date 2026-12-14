# ai-builder-setup

Automated, self-healing Rust CLI tool to set up **Local AI App Builders** ([Bolt.diy](https://github.com/stackblitz-labs/bolt.diy) and [OpenHands](https://github.com/All-Hands-AI/OpenHands)) alongside **Ollama** across major Linux distributions.

Run full-stack AI app generation completely offline on your own hardware without cloud API keys.

---

## Features

* **Multi-Distro Linux Support:** Automatically detects your Linux distribution via `/etc/os-release` and uses the native package manager (`pacman`, `apt`, or `dnf`).
* **Hardware-Aware Model Selection:** Audits CPU cores, total RAM, and GPU hardware (NVIDIA CUDA / AMD ROCm) to recommend optimal `qwen2.5-coder` model sizes.
* **Self-Healing Engine (`healer`):**
  * Automatically configures `PATH` using native syntax for **Fish** (`fish_add_path`), **Zsh**, or **Bash**.
  * Normalizes `TERM` variables for GPU-accelerated terminals (**Kitty**, **Alacritty**, **WezTerm**) to avoid Docker/TUI rendering glitches.
  * Clears stale package manager lock files (`db.lck` / `dpkg`) and migrates deprecated `.env` keys.
* **Post-Install Cache Cleanup:** Reclaims disk space after setup by pruning dangling Docker build layers, temporary frontend build caches, and uninstalled package archives.
* **Interactive & Headless Modes:** Run with guided terminal prompts or pass `--auto` for zero-touch setup.

---

## Quick Setup (One-Line Installer)

Run the included `install.sh` script to automatically install Rust (if missing), clone the repository, and compile the CLI:

```bash
curl -fsSL https://raw.githubusercontent.com/Sukimori/ai-builder-setup/main/install.sh | bash
```

---

## Manual Installation & Prerequisites

### System Requirements
* **OS:** Linux (Arch-based, Debian/Ubuntu-based, or Fedora/RHEL-based)
* **RAM:** Minimum 8 GB (16 GB+ recommended for 7B+ models)
* **Disk Space:** 15–25 GB free space for Docker images and local LLM weights
* **Privileges:** `sudo` access for installing packages and configuring Docker

### Build from Source

1. **Install Rust Toolchain** (if not installed):
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source "$HOME/.cargo/env"
   ```

2. **Clone & Build:**
   ```bash
   git clone https://github.com/Sukimori/ai-builder-setup.git
   cd ai-builder-setup
   cargo build --release
   ```

---

## Usage

Run the compiled binary directly from the project directory (`~/ai-builder-setup`):

### Interactive Mode
Launch the hardware audit and interactive setup menu:
```bash
./target/release/ai-builder-setup
```

### Zero-Touch Automated Mode
Automatically install Bolt.diy and pull the best coding model for your hardware without prompts:
```bash
./target/release/ai-builder-setup --auto
```

### CLI Options

```text
Usage: ai-builder-setup [OPTIONS]

Options:
  -a, --auto                 Run non-interactively using recommended defaults for your hardware
  -b, --builder <BUILDER>    Choose which AI App Builder to deploy [possible values: bolt, openhands]
  -m, --model <MODEL>        Specify the Ollama model tag to pull (e.g., qwen2.5-coder:7b)
  -d, --dir <DIR>            Custom installation directory (defaults to ~/local-ai-builder)
      --skip-model           Skip pulling the Ollama LLM model
      --no-clean             Keep package manager and Docker build caches after setup
  -h, --help                 Print help
  -V, --version              Print version
```

#### Examples

```bash
# Deploy OpenHands with Qwen 2.5 Coder (7B)
./target/release/ai-builder-setup --builder openhands --model qwen2.5-coder:7b

# Deploy Bolt.diy to a custom folder and keep build caches
./target/release/ai-builder-setup --builder bolt --dir ~/dev/ai-builder --no-clean
```

---

## Accessing Your AI App Builder

Once setup finishes, open your browser and visit:
* **Bolt.diy:** `http://localhost:5173`
* **OpenHands:** `http://localhost:3000`

> **Docker Group Note:** During installation, your user is added to the `docker` group. If manual `docker` commands return a permission denied error afterward, log out and log back in (or run `newgrp docker`).

---

## Project Structure

```text
ai-builder-setup/
├── Cargo.toml           # Crate dependencies and release binary optimizations
├── install.sh           # Automated clone & build script
├── LICENSE              # MIT License
├── README.md            # Project documentation
└── src/
    ├── main.rs          # CLI argument parsing (Clap) and workflow orchestration
    ├── detector.rs      # Linux distro, RAM, CPU, and NVIDIA/AMD GPU detection
    ├── healer.rs        # Shell/terminal fixes, lock recovery, and disk cache cleanup
    ├── installer.rs     # System package installation, Docker daemon, and Ollama setup
    └── builder.rs       # Repository cloning, .env configuration, and container launch
```

---

## License

Distributed under the **MIT License**. See [LICENSE](LICENSE) for details.