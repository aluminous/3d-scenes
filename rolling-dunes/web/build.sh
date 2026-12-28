#!/bin/bash
# web/build.sh OUT_FOLDER: the page as static files. Serve them over http: browsers do not load modules from files.
# Needs the wasm32-unknown-unknown target, wasm-bindgen 0.2.130 and a recent wasm-opt
# (binaryen; npm has it; version 108, which Ubuntu brings, breaks the file).
set -e
mkdir -p "$1"
out=$(cd "$1" && pwd)
cd "$(dirname "$0")/.."
target=${CARGO_TARGET_DIR:-target}
# simd: shadows are worked out several points at a time
RUSTFLAGS="-C target-feature=+simd128" cargo build --release -q -p web --target wasm32-unknown-unknown
wasm-bindgen --target web --no-typescript --out-dir "$out" "$target"/wasm32-unknown-unknown/release/web.wasm
# only what every browser with WebGPU has: with --all-features the file does not load
wasm-opt -O3 --mvp-features --enable-bulk-memory --enable-bulk-memory-opt --enable-reference-types \
  --enable-call-indirect-overlong --enable-sign-ext --enable-mutable-globals --enable-nontrapping-float-to-int \
  --enable-multivalue --enable-simd "$out/web_bg.wasm" -o "$out/web_bg.wasm"
cp web/index.html web/page.js "$out"
# what hands do, and how the controls look, is the same in every scene; which there are stands in scene.json
cp ../controls/web/{hands.js,panel.js,panel.css} wallpaper/scene.json "$out"
# the shaders for GSR 2 are inside, and its license comes along with every copy of them
cp core/src/shaders/gsr2-license.txt "$out"
