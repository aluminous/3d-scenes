#!/bin/sh
# Builds the page into web/dist, to be served by any web server.
# What it needs is at the top of shared/web/wasm.sh, which makes the engine.
set -e
cd "$(dirname "$0")"
rm -rf dist && mkdir -p dist
# every browser with WebGPU has simd128, and with it the textures are drawn in less time
../../shared/web/wasm.sh --simd --name city unfinished-city-web dist
cp index.html page.js lettering.js ../wallpaper/scene.json ../../controls/web/hands.js ../../controls/web/panel.js ../../controls/web/panel.css dist/
