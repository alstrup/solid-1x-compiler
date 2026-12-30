#!/bin/sh
# Builds solid-1x-compiler.wasm next to index.mjs, with the toolchain rust-toolchain.toml pins.
# Needs: rustup target add wasm32-unknown-unknown.
# Cargo hashes the absolute path of a path dependency into symbol names, so the tracked sources
# are copied to one fixed folder and built there. Any checkout then gives the same bytes.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../.." && pwd)
build=/tmp/solid-1x-compiler-wasm-build
cargo_home=${CARGO_HOME:-$HOME/.cargo}
rm -rf /tmp/solid-1x-compiler-wasm-build
mkdir -p "$build"
(cd "$repo" && git ls-files -z packages/compiler packages/compiler-wasm rust-toolchain.toml | tar --null -T - -cf -) | tar -xf - -C "$build"
cd "$build/packages/compiler-wasm"
RUSTFLAGS="--remap-path-prefix=$cargo_home=/cargo" CARGO_TARGET_DIR="$here/target" \
  cargo build --release --locked --target wasm32-unknown-unknown
cp "$here/target/wasm32-unknown-unknown/release/solid_1x_compiler_wasm.wasm" "$here/solid-1x-compiler.wasm"
rm -rf /tmp/solid-1x-compiler-wasm-build
cd "$here" && sha256sum solid-1x-compiler.wasm
