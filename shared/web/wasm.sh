#!/bin/bash
# The step that every scene's web build shares: compiles a crate to WebAssembly, lets wasm-bindgen make the files a page loads,
# and makes them smaller with wasm-opt. Run it in the scene's folder, where cargo finds the crate.
#
#   wasm.sh [--name NAME] [--profile PROFILE] [--simd] [--no-opt] PACKAGE OUT_FOLDER [cargo options]
#
# writes OUT_FOLDER/NAME.js and OUT_FOLDER/NAME_bg.wasm. NAME is the package's name if not given.
#   --profile  the cargo profile, release if not given
#   --simd     also uses the wide registers (simd128), which every browser with WebGPU has
#   --no-opt   leaves wasm-opt out, for builds that should be quick
#
# Needs the wasm32-unknown-unknown target and wasm-bindgen in the version of the scene's Cargo.lock (0.2.130). Without binaryen's
# wasm-opt the page works, but is larger and a little slower. $WASM_BINDGEN and $WASM_OPT name them when they are not on the path.
set -euo pipefail
name='' profile=release simd='' opt=1
while [[ ${1-} == --* ]]; do
  case $1 in
    --name) name=$2; shift ;;
    --profile) profile=$2; shift ;;
    --simd) simd=1 ;;
    --no-opt) opt='' ;;
    *) echo "wasm.sh: what is $1?" >&2; exit 2 ;;
  esac
  shift
done
package=${1:?which package?} out=${2:?where to?}
shift 2
name=${name:-${package//-/_}}

[ -z "$simd" ] || export RUSTFLAGS="${RUSTFLAGS-} -C target-feature=+simd128"
cargo build --package "$package" --profile "$profile" --target wasm32-unknown-unknown "$@"
target=$(cargo metadata --format-version 1 --no-deps | sed 's/.*"target_directory":"\([^"]*\)".*/\1/')
mkdir -p "$out"
"${WASM_BINDGEN:-wasm-bindgen}" --target web --no-typescript --out-dir "$out" --out-name "$name" \
  "$target/wasm32-unknown-unknown/$profile/${package//-/_}.wasm"

[ -n "$opt" ] || exit 0
wasm_opt=${WASM_OPT:-wasm-opt}
if ! command -v "$wasm_opt" > /dev/null; then
  echo "wasm-opt (from binaryen) is missing: the page works, but is larger and a little slower" >&2
  exit 0
fi
# Only what every browser with WebGPU has. Named one by one, for with --all-features the file does not load.
if ! "$wasm_opt" -O3 --mvp-features --enable-bulk-memory --enable-bulk-memory-opt --enable-reference-types \
  --enable-call-indirect-overlong --enable-sign-ext --enable-mutable-globals --enable-nontrapping-float-to-int \
  --enable-multivalue ${simd:+--enable-simd} "$out/${name}_bg.wasm" -o "$out/${name}_bg.wasm"; then
  echo "wasm-opt failed. An old one does not know these options: the web site is built with binaryen 133." >&2
  exit 1
fi
