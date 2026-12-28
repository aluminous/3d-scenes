#!/bin/bash
# web/build.sh out-dir [cargo options]: the page as static files. Serve them over http: browsers do not load modules from files.
# What it needs is at the top of shared/web/wasm.sh, which makes the engine.
set -e
OUT=$(mkdir -p "$1" && cd "$1" && pwd); shift; cd "$(dirname "$0")/.."
../shared/web/wasm.sh web "$OUT" "$@"
# how the controls look and work is the same in every scene; which there are stands in scene.json
cp web/index.html web/main.js ../controls/web/{hands.js,panel.js,panel.css} wallpaper/scene.json "$OUT"
