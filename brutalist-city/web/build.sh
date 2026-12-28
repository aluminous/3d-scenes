#!/bin/bash
# web/build.sh OUT_FOLDER: the page as static files. Serve them over http: browsers do not load modules from files.
# Needs the wasm32-unknown-unknown target, wasm-bindgen 0.2.130 and binaryen's wasm-opt.
set -e
mkdir -p "$1/webgl"
out=$(cd "$1" && pwd)
cd "$(dirname "$0")/.."
cargo build --release -q -p web --target wasm32-unknown-unknown
wasm-bindgen --target web --no-typescript --out-dir "$out" \
  "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/web.wasm"
# only what every browser with WebGPU has: with --all-features the file does not load
wasm-opt -O3 --mvp-features --enable-bulk-memory --enable-bulk-memory-opt --enable-reference-types \
  --enable-call-indirect-overlong --enable-sign-ext --enable-mutable-globals --enable-nontrapping-float-to-int \
  --enable-multivalue "$out/web_bg.wasm" -o "$out/web_bg.wasm"
# the same page as the original, which takes over in browsers without WebGPU
sed 's|src="js/main.js"|src="main.js"|; s|^<style>$|<link rel="stylesheet" href="panel.css">\n<style>|' index.html > "$out/index.html"
cp web/main.js web/worker.js "$out"
cp js/*.js "$out/webgl"
# what hands do and how the controls work is the same in every scene
cp ../controls/web/*.{js,css} wallpaper/scene.json "$out"
# the shaders for GSR 2 are inside, and its license comes along with every copy of them
cp core/src/shaders/gsr2-license.txt "$out"
