#!/bin/bash
# web/build.sh OUT_FOLDER: the page as static files. Serve them over http: browsers do not load modules from files.
# What it needs is at the top of shared/web/wasm.sh, which makes the engine.
set -e
mkdir -p "$1"
out=$(cd "$1" && pwd)
cd "$(dirname "$0")/.."
../shared/web/wasm.sh web "$out" -q
cp web/index.html web/main.js web/worker.js web/sound.js "$out"
# what hands do and how the controls work is the same in every scene
cp ../controls/web/*.{js,css} wallpaper/scene.json "$out"
# the shaders for GSR 2 are inside, and its license comes along with every copy of them
cp core/src/shaders/gsr2-license.txt "$out"
