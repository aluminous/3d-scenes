#!/bin/bash
# Build the web page into dist/. What it needs is at the top of shared/web/wasm.sh, which makes the engine.
# usage: build.sh [release|fast]
set -e
cd "$(dirname "$0")"
P=${1:-release}
# only the release is worth the time that wasm-opt takes
quick=''
[ "$P" = release ] || quick=--no-opt
../shared/web/wasm.sh --name yard --profile "$P" $quick overgrown-yard dist --lib --no-default-features
cp web/* ../controls/web/*.{js,css} wallpaper/scene.json dist/
ls -la dist
