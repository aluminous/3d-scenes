#!/bin/sh
# Builds the page into dist/, ready to be served by any web server.
# Needs the target wasm32-unknown-unknown and wasm-bindgen-cli in the version that Cargo.lock names.
set -eu
cd "$(dirname "$0")"
target="${CARGO_TARGET_DIR:-target}"
cargo build --package web --release --target wasm32-unknown-unknown
rm -rf dist
mkdir -p dist
cp -r crates/web/page/. ../assets ../wallpaper/scene.json dist/
cp ../../controls/web/hands.js ../../controls/web/panel.js ../../controls/web/panel.css dist/
wasm-bindgen --target web --no-typescript --out-dir dist/pkg "$target/wasm32-unknown-unknown/release/web.wasm"
if command -v wasm-opt >/dev/null; then
  wasm-opt -O3 --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext --enable-mutable-globals \
    --enable-reference-types -o dist/pkg/web_bg.wasm dist/pkg/web_bg.wasm
else
  echo "wasm-opt (from binaryen) is missing: the page works, but is larger and a little slower" >&2
fi
du -sh dist/pkg/web_bg.wasm
