#!/bin/sh
# Builds the page into web/dist, to be served by any web server.
# Needs Rust with the target wasm32-unknown-unknown and wasm-bindgen-cli 0.2.130. With wasm-opt at hand (or named in $WASM_OPT) the
# result is smaller and a little faster.
set -e
cd "$(dirname "$0")"
# every browser with WebGPU has simd128, and with it the textures are drawn in less time
RUSTFLAGS="$RUSTFLAGS -C target-feature=+simd128" cargo build --release --target wasm32-unknown-unknown
target=$(cargo metadata --format-version 1 --no-deps | sed 's/.*"target_directory":"\([^"]*\)".*/\1/')
rm -rf dist && mkdir -p dist
wasm-bindgen --target web --no-typescript --out-name city --out-dir dist "$target/wasm32-unknown-unknown/release/unfinished_city_web.wasm"
opt=${WASM_OPT:-wasm-opt}
if command -v ${opt%% *} >/dev/null; then
  # only what every browser with WebGPU knows; with all features on, the result does not load
  $opt -O3 --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext --enable-mutable-globals --enable-reference-types \
    --enable-multivalue --enable-simd dist/city_bg.wasm -o dist/city_bg.wasm
fi
# the page shares its lettering with the first version, and goes on to that where there is no WebGPU
cp index.html page.js ../wallpaper/scene.json ../../controls/web/hands.js ../../controls/web/panel.js ../../controls/web/panel.css dist/
cp ../index.html dist/original.html
mkdir dist/js && cp ../js/*.js dist/js/
