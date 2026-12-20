#!/usr/bin/env bash
set -euo pipefail

if [[ "${EUID}" -eq 0 ]]; then
  printf 'Run this script as a non-root user.\n' >&2
  exit 1
fi

if ! command -v curl >/dev/null 2>&1; then
  printf 'curl is required. Install it with your system package manager, then rerun this script.\n' >&2
  exit 1
fi

if ! command -v rustup >/dev/null 2>&1; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain stable
fi

export PATH="${CARGO_HOME:-$HOME/.cargo}/bin:$PATH"

rustup toolchain install stable --profile minimal
rustup default stable
rustup component add rustfmt clippy
rustup target add \
  aarch64-unknown-linux-gnu \
  armv7-unknown-linux-gnueabihf \
  thumbv6m-none-eabi \
  thumbv7em-none-eabihf \
  thumbv7m-none-eabi \
  thumbv8m.main-none-eabihf \
  wasm32-unknown-unknown \
  wasm32-wasip1

rustc --version
cargo --version
rustup target list --installed
