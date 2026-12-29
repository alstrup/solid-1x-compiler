#!/bin/sh
# Builds solid-1x-compiler.wasm next to index.mjs. Needs: rustup target add wasm32-unknown-unknown
set -eu
cd "$(dirname "$0")"
cargo build --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/solid_1x_compiler_wasm.wasm solid-1x-compiler.wasm
