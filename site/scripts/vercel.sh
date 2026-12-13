#!/usr/bin/env bash
# Vercel builds from the repository root so the guide can run the Rust examples.
set -euo pipefail

bun_version=$(sed -n 's/^bun = "\([^"]*\)".*/\1/p' mise.toml)
rust_version=$(sed -n 's/^rust = { version = "\([^"]*\)".*/\1/p' mise.toml)
: "${bun_version:?Missing Bun version in mise.toml}" "${rust_version:?Missing Rust version in mise.toml}"

if [[ "$(bun --version 2>/dev/null || true)" != "$bun_version" ]]; then
  export BUN_INSTALL="$HOME/.bun"
  curl -fsSL --retry 3 https://bun.sh/install | bash -s -- "bun-v$bun_version"
  export PATH="$BUN_INSTALL/bin:$PATH"
fi

if [[ "$(rustc --version 2>/dev/null || true)" != "rustc $rust_version "* ]]; then
  if command -v rustup >/dev/null; then
    rustup toolchain install "$rust_version" --profile minimal
  else
    curl -fsSL --retry 3 https://sh.rustup.rs | sh -s -- -y --no-modify-path --profile minimal --default-toolchain "$rust_version"
    export PATH="$HOME/.cargo/bin:$PATH"
  fi
  export RUSTUP_TOOLCHAIN="$rust_version"
fi

bun install --cwd site --frozen-lockfile --ignore-scripts
bun run --cwd site build
