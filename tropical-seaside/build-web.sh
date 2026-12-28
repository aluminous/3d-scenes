#!/bin/sh
# Build the web page into ./dist. Pass --quick for a faster, larger build.
set -e
cd "$(dirname "$0")"
profile=wasm
[ "$1" = "--quick" ] && profile=shot
cargo build --profile $profile -p cove-web --target wasm32-unknown-unknown
mkdir -p dist/engine
wasm-bindgen --target web --no-typescript --remove-name-section --remove-producers-section \
  --out-dir dist/engine --out-name cove target/wasm32-unknown-unknown/$profile/cove_web.wasm
cp crates/cove-web/web/index.html crates/cove-web/web/sound.js crates/cove-web/web/scene.json crates/cove-web/web/poster.jpg dist/
# how the controls look and work is the same in every scene; which there are stands in scene.json
cp ../controls/web/hands.js ../controls/web/panel.js ../controls/web/panel.css dist/
sed "s/ENGINE_BYTES = 1;/ENGINE_BYTES = $(wc -c < dist/engine/cove_bg.wasm);/" crates/cove-web/web/page.js > dist/page.js
ls -la dist dist/engine
