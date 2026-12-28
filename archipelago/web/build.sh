#!/bin/bash
# web/build.sh out-dir [cargo options]: the page as static files. Serve them over http: browsers do not load modules from files.
# What it needs is at the top of shared/web/wasm.sh, which makes the engine.
# With WebGPU alone it is about a fifth of the size: web/build.sh out --no-default-features --features webgpu
set -e
OUT=$(mkdir -p "$1" && cd "$1" && pwd); shift; cd "$(dirname "$0")/.."
../shared/web/wasm.sh web "$OUT" "$@"
cp web/index.html web/main.js "$OUT"
