#!/usr/bin/env bash
set -e

REPO_URL="https://github.com/Sukimori/ai-builder-setup.git"
TARGET_DIR="$HOME/ai-builder-setup"

echo "=== Setting up ai-builder-setup ==="

# 1. Check and install Rust toolchain if missing
if ! command -v cargo &> /dev/null; then
    echo "[+] Rust/Cargo not found. Installing via rustup..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source "$HOME/.cargo/env"
fi

# 2. Clone or update repository
if [ -d "$TARGET_DIR" ]; then
    echo "[+] Updating existing repository at $TARGET_DIR..."
    cd "$TARGET_DIR"
    git pull
else
    echo "[+] Cloning repository from $REPO_URL..."
    git clone "$REPO_URL" "$TARGET_DIR"
    cd "$TARGET_DIR"
fi

# 3. Compile release binary
echo "[+] Building release binary (this may take a moment)..."
cargo build --release

echo "=== Setup complete! ==="
echo "Run './target/release/ai-builder-setup' inside $TARGET_DIR to get started."