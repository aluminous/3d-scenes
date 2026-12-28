#!/bin/sh
# Builds the web page into web/dist. Serve that folder over HTTP to look at it.
# What it needs is at the top of shared/web/wasm.sh, which makes the engine.
set -e
cd "$(dirname "$0")"
rm -rf dist
mkdir dist
# Every browser with WebGPU has the wide registers too
../../shared/web/wasm.sh --simd --name sea cube-of-sea-web dist/sea
cp -r index.html style.css js dist/
mkdir dist/webgl
cp -r ../webgl/js dist/webgl/
