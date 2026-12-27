#!/usr/bin/env bash
# Build produksi. Dipakai Vercel, dan bisa dijalankan di komputer sendiri.
set -euo pipefail
cd "$(dirname "$0")"

TRUNK_VERSION=0.22.3

if ! command -v cargo >/dev/null; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain none
fi
export PATH="${CARGO_HOME:-$HOME/.cargo}/bin:$PWD/.bin:$PATH"
rustup toolchain install   # versi dan target dibaca dari rust-toolchain.toml

if ! command -v trunk >/dev/null; then
  mkdir -p .bin
  curl -sSfL "https://github.com/trunk-rs/trunk/releases/download/v${TRUNK_VERSION}/trunk-x86_64-unknown-linux-musl.tar.gz" | tar xz -C .bin
fi

# Angka yang tidak cocok dengan aturan menggagalkan build, jadi tidak pernah tayang.
cargo test --locked -p dividen-core
cd app && trunk build --release --locked
