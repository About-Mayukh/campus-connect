#!/usr/bin/env bash
set -euo pipefail

# Ensure we always have a writable local bin directory on PATH
LOCAL_BIN="${HOME}/.local/bin"
mkdir -p "$LOCAL_BIN"
export PATH="$LOCAL_BIN:$PATH"

# Install Rust only if rustup is missing; source cargo env only if present
if ! command -v rustup >/dev/null 2>&1; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable
fi
if [ -f "${CARGO_HOME:-$HOME/.cargo}/env" ]; then
  # shellcheck source=/dev/null
  source "${CARGO_HOME:-$HOME/.cargo}/env"
elif [ -f "$HOME/.cargo/env" ]; then
  # shellcheck source=/dev/null
  source "$HOME/.cargo/env"
fi

rustup target add wasm32-unknown-unknown

# Use static musl binaries to avoid GLIBC version mismatches on Amazon Linux / Vercel
ARCH="$(uname -m)"
if ! command -v trunk >/dev/null 2>&1; then
  curl -sSfL "https://github.com/trunk-rs/trunk/releases/latest/download/trunk-${ARCH}-unknown-linux-musl.tar.gz" \
    | tar -xz -C "$LOCAL_BIN"
fi

# Install Node dependencies (Tailwind CSS v4 CLI + @supabase/supabase-js)
npm ci

# Build release WebAssembly bundle into dist/
trunk build --release
