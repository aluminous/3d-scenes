#!/bin/bash
# web/build.sh out-dir [cargo options]: the page as static files. Serve them over http: browsers do not load modules from files.
# Needs the wasm32-unknown-unknown target, wasm-bindgen 0.2.130 and binaryen's wasm-opt.
# With WebGPU alone it is about a fifth of the size: web/build.sh out --no-default-features --features webgpu
set -e
OUT=$(mkdir -p "$1" && cd "$1" && pwd); shift; cd "$(dirname "$0")/.."; T=${CARGO_TARGET_DIR:-target}
cargo build --release -p web --target wasm32-unknown-unknown "$@"
wasm-bindgen --target web --no-typescript --out-dir "$OUT" "$T/wasm32-unknown-unknown/release/web.wasm"
# only features every current browser has; --all-features makes a file browsers refuse
wasm-opt -O3 --mvp-features --enable-bulk-memory --enable-bulk-memory-opt --enable-reference-types --enable-call-indirect-overlong --enable-sign-ext --enable-mutable-globals --enable-nontrapping-float-to-int --enable-multivalue "$OUT/web_bg.wasm" -o "$OUT/web_bg.wasm"
# how the controls look and work is the same in every scene; which there are stands in scene.json
cp web/index.html web/main.js ../controls/web/{hands.js,panel.js,panel.css} wallpaper/scene.json "$OUT"
