#!/bin/sh
# Builds the page into web/dist, to be served by any web server.
# What it needs is at the top of shared/web/wasm.sh, which makes the engine.
set -e
cd "$(dirname "$0")"
rm -rf dist && mkdir -p dist
# every browser with WebGPU has simd128, and with it the textures are drawn in less time
../../shared/web/wasm.sh --simd --name city unfinished-city-web dist
# the page shares its lettering with the first version, and falls back on that where there is no WebGPU
cp index.html page.js dist/
mkdir dist/js && cp ../js/*.js dist/js/
