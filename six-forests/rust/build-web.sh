#!/bin/sh
# Builds the page into dist/, ready to be served by any web server.
# What it needs is at the top of shared/web/wasm.sh, which makes the engine.
set -eu
cd "$(dirname "$0")"
rm -rf dist
mkdir -p dist
cp -r crates/web/page/. ../assets ../wallpaper/scene.json dist/
cp ../../controls/web/hands.js ../../controls/web/panel.js ../../controls/web/panel.css dist/
../../shared/web/wasm.sh web dist/pkg
du -sh dist/pkg/web_bg.wasm
