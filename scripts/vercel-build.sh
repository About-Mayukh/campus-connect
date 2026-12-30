#!/usr/bin/env bash
set -euo pipefail

# Install Rust + WASM target if not already present in the build image
if ! command -v rustup >/dev/null 2>&1; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable
fi
# shellcheck source=/dev/null
source "$HOME/.cargo/env"

rustup target add wasm32-unknown-unknown

# Install prebuilt Trunk binary if not already present
if ! command -v trunk >/dev/null 2>&1; then
  curl -sSfL https://github.com/trunk-rs/trunk/releases/latest/download/trunk-x86_64-unknown-linux-gnu.tar.gz \
    | tar -xz -C "$HOME/.cargo/bin"
fi

# Install Node dependencies (Tailwind CSS v4 CLI + @supabase/supabase-js)
npm ci

# Build release WebAssembly bundle into dist/
trunk build --release
