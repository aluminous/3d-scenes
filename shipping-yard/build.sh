#!/bin/bash
# Build the web page into dist/. Needs the wasm32-unknown-unknown target,
# wasm-bindgen 0.2.130 and, for a smaller file, binaryen's wasm-opt.
# usage: build.sh [release|fast]
set -e
cd "$(dirname "$0")"
P=${1:-release}
if [ "$P" = release ]; then cargo build --release --target wasm32-unknown-unknown --lib --no-default-features
else cargo build --profile "$P" --target wasm32-unknown-unknown --lib --no-default-features; fi
mkdir -p dist
"${WASM_BINDGEN:-wasm-bindgen}" --target web --no-typescript --out-dir dist --out-name yard "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/$P/overgrown_yard.wasm"
if [ "$P" = release ] && command -v "${WASM_OPT:-wasm-opt}" >/dev/null; then
  "${WASM_OPT:-wasm-opt}" -O3 --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext --enable-mutable-globals --enable-reference-types --enable-multivalue -o dist/yard_opt.wasm dist/yard_bg.wasm
  mv dist/yard_opt.wasm dist/yard_bg.wasm
fi
cp web/* dist/
ls -la dist
