#!/bin/bash
# web/build.sh OUT_FOLDER: the page as static files. Serve them over http: browsers do not load modules from files.
# What it needs is at the top of shared/web/wasm.sh, which makes the engine.
set -e
mkdir -p "$1/webgl"
out=$(cd "$1" && pwd)
cd "$(dirname "$0")/.."
../shared/web/wasm.sh web "$out" -q
# the same page as the original, which takes over in browsers without WebGPU
sed 's|src="js/main.js"|src="main.js"|' index.html > "$out/index.html"
cp web/main.js web/worker.js "$out"
cp js/*.js "$out/webgl"
# what hands do is the same in every scene
cp ../controls/web/*.js "$out"
# the shaders for GSR 2 are inside, and its license comes along with every copy of them
cp core/src/shaders/gsr2-license.txt "$out"
