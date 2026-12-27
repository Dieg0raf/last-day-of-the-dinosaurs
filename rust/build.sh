#!/bin/sh
# Builds the simulation core and writes it into ../js/core-wasm.js so the page also opens from a folder.
# Needs Rust with the wasm32-unknown-unknown target: rustup target add wasm32-unknown-unknown
set -e
cd "$(dirname "$0")"
RUSTFLAGS="-C target-feature=+simd128,+bulk-memory,+nontrapping-fptoint" cargo build --release --target wasm32-unknown-unknown --target-dir "${TARGET_DIR:-target}"
W="${TARGET_DIR:-target}/wasm32-unknown-unknown/release/lastafternoon.wasm"
mkdir -p ../js
printf '// Built from rust/ by rust/build.sh. The source is in rust/src.\nLA.wasm = "%s";\n' "$(base64 < "$W" | tr -d '\n')" > ../js/core-wasm.js
ls -l "$W" ../js/core-wasm.js
