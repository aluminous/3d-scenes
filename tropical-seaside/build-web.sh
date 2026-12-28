#!/bin/sh
# Build the web page into ./dist. Pass --quick for a faster, larger build.
# What it needs is at the top of shared/web/wasm.sh, which makes the engine.
set -e
cd "$(dirname "$0")"
how="--profile wasm"
[ "$1" = "--quick" ] && how="--profile shot --no-opt"
../shared/web/wasm.sh --name cove $how cove-web dist/engine
cp crates/cove-web/web/index.html crates/cove-web/web/sound.js crates/cove-web/web/scene.json crates/cove-web/web/poster.jpg dist/
# how the controls look and work is the same in every scene; which there are stands in scene.json
cp ../controls/web/hands.js ../controls/web/panel.js ../controls/web/panel.css dist/
sed "s/ENGINE_BYTES = 1;/ENGINE_BYTES = $(wc -c < dist/engine/cove_bg.wasm);/" crates/cove-web/web/page.js > dist/page.js
ls -la dist dist/engine
