#!/usr/bin/env bash
set -euo pipefail

export PATH="$HOME/.cargo/bin:$PATH"

# Install Rust and the wasm32 target if not already present (e.g. on Vercel)
if ! command -v rustc >/dev/null 2>&1 || ! command -v cargo >/dev/null 2>&1; then
  echo "Installing Rust toolchain..."
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | \
    sh -s -- -y --default-toolchain stable --profile minimal --target wasm32-unknown-unknown
  # shellcheck disable=SC1091
  source "$HOME/.cargo/env"
fi

# Ensure wasm32-unknown-unknown target is installed
if ! rustup target list --installed | grep -qx "wasm32-unknown-unknown"; then
  echo "Adding wasm32-unknown-unknown target..."
  rustup target add wasm32-unknown-unknown
fi

# Install static musl Trunk binary if not already present
TRUNK_VERSION="v0.22.3"
if ! command -v trunk >/dev/null 2>&1; then
  echo "Installing Trunk ${TRUNK_VERSION}..."
  mkdir -p "$HOME/.cargo/bin"
  ARCH="$(uname -m)"
  case "$ARCH" in
    x86_64) TRUNK_TARGET="x86_64-unknown-linux-musl" ;;
    aarch64|arm64) TRUNK_TARGET="aarch64-unknown-linux-musl" ;;
    *) echo "Unsupported architecture: $ARCH" >&2; exit 1 ;;
  esac
  curl -sSL "https://github.com/trunk-rs/trunk/releases/download/${TRUNK_VERSION}/trunk-${TRUNK_TARGET}.tar.gz" | \
    tar -xz -C "$HOME/.cargo/bin"
fi

echo "Building Tailwind CSS..."
npm run build:css

echo "Building Rust/Leptos WASM bundle..."
trunk build --release
