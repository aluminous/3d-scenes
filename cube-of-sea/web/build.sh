#!/bin/sh
# Builds the web page into web/dist. Serve that folder over HTTP to look at it.
# Needs Rust with the target wasm32-unknown-unknown, and wasm-bindgen 0.2.130 (cargo install wasm-bindgen-cli --version 0.2.130).
# With wasm-opt from binaryen in the path, the result is smaller and a little faster.
set -e
cd "$(dirname "$0")"
# Every browser with WebGPU has the wide registers too
RUSTFLAGS="-C target-feature=+simd128" cargo build --release --target wasm32-unknown-unknown
rm -rf dist
mkdir dist
wasm-bindgen --target web --no-typescript --out-dir dist/sea --out-name sea target/wasm32-unknown-unknown/release/cube_of_sea_web.wasm
if command -v wasm-opt > /dev/null; then
  wasm-opt -O3 --enable-simd --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext --enable-mutable-globals --enable-reference-types --enable-multivalue -o dist/sea/small.wasm dist/sea/sea_bg.wasm
  mv dist/sea/small.wasm dist/sea/sea_bg.wasm
fi
cp -r index.html style.css js ../wallpaper/scene.json ../wallpaper/cubes.svg ../../controls/web/hands.js ../../controls/web/panel.js ../../controls/web/panel.css dist/
