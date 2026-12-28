#!/bin/bash
# web/build.sh OUT_FOLDER: the page as static files. Serve them over http: browsers do not load modules from files.
# Needs the wasm32-unknown-unknown target, wasm-bindgen 0.2.130 and binaryen's wasm-opt.
set -e
mkdir -p "$1"
out=$(cd "$1" && pwd)
cd "$(dirname "$0")/.."
target=${CARGO_TARGET_DIR:-target}
cargo build --release -q -p web --target wasm32-unknown-unknown
wasm-bindgen --target web --no-typescript --out-dir "$out" "$target"/wasm32-unknown-unknown/release/web.wasm
# only what every browser with WebGPU has: with --all-features the file does not load
wasm-opt -O3 --mvp-features --enable-bulk-memory --enable-bulk-memory-opt --enable-reference-types \
  --enable-call-indirect-overlong --enable-sign-ext --enable-mutable-globals --enable-nontrapping-float-to-int \
  --enable-multivalue "$out/web_bg.wasm" -o "$out/web_bg.wasm"
# how the controls look and work is the same in every scene; which there are stands in scene.json
cp web/index.html web/page.js ../controls/web/{hands.js,panel.js,panel.css} wallpaper/scene.json "$out"
