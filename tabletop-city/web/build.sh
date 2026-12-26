#!/bin/bash
# web/build.sh OUT_FOLDER: the page as static files. Serve them over http: browsers do not load modules from files.
# Needs the wasm32-unknown-unknown target and wasm-bindgen 0.2.130; with binaryen's wasm-opt the file gets smaller.
set -e
mkdir -p "$1"
out=$(cd "$1" && pwd)
cd "$(dirname "$0")/.."
target=${CARGO_TARGET_DIR:-target}
cargo build --release -q -p web --target wasm32-unknown-unknown
wasm-bindgen --target web --no-typescript --out-dir "$out" "$target"/wasm32-unknown-unknown/release/web.wasm
if command -v wasm-opt >/dev/null; then
  # only what every browser with WebGPU has: with --all-features the file does not load
  wasm-opt -O3 --mvp-features --enable-bulk-memory --enable-bulk-memory-opt --enable-reference-types \
    --enable-call-indirect-overlong --enable-sign-ext --enable-mutable-globals --enable-nontrapping-float-to-int \
    --enable-multivalue "$out/web_bg.wasm" -o "$out/web_bg.wasm"
fi
# the page is that of the original, with the new script in place of the old one
sh build.sh
python3 - "$out" <<'P'
import re, shutil, sys
page = open('src/page.html').read()
page, found = re.subn(r'<script type="importmap">.*?</script>\n<script type="module">.*?</script>',
                      '<script type="module" src="page.js"></script>', page, flags=re.S)
assert found == 1, 'the scripts of the page have changed'
page = page.replace('JavaScript and WebGL 2', 'JavaScript').replace('Loading the 3D library', 'Loading')
page = page.replace('A WebGL showcase', 'A WebGPU showcase').replace('%THUMBS%', 'places.webp')
open(sys.argv[1] + '/index.html', 'w').write(page)
# the shaders for GSR 2 are inside, and its license comes along with every copy of them
for a, b in [('web/page.js', 'page.js'), ('src/places.webp', 'places.webp'), ('index.html', 'original.html'),
             ('core/src/shaders/lens/gsr2-license.txt', 'gsr2-license.txt')]:
    shutil.copy(a, f'{sys.argv[1]}/{b}')
P
