#!/bin/bash
# Pictures of the page and of the Rust scene with the same software driver, and how far they differ.
#   tools/compare/compare.sh [name:key=value,.. ...]     without any: all nine places
# Pictures go to out/compare/{page,rust}, and side by side to out/compare. The page's are kept: delete them after changing parts/.
# DRIVER=lavapipe (the default) or swiftshader, the one that comes with Chromium. Both sides must use the same one, or their times
# say nothing: here `chromium` is a wrapper that takes a faster SwiftShader if it is not told otherwise.
set -e
cd "$(dirname "$0")/../.."
shots=("$@")
[ $# -gt 0 ] || for i in 0 1 2 3 4 5 6 7 8; do shots+=("place$i:place=$i,size=960x540"); done
case ${DRIVER:=lavapipe} in
  lavapipe) export CHROMIUM_WEBGL_RENDERER=lavapipe-patched; icd=/opt/lavapipe/lvp_icd.json ;;
  swiftshader) export CHROMIUM_WEBGL_RENDERER=swiftshader; icd=$(ls /opt/pw-browsers/chromium-*/chrome-linux64/vk_swiftshader_icd.json | head -1) ;;
esac
out=out/compare/$DRIVER
mkdir -p $out/page $out/rust
bash parts/build.sh > /dev/null
new=()
for s in "${shots[@]}"; do [ -e "$out/page/${s%%:*}.png" ] || new+=("$s"); done
[ ${#new[@]} -eq 0 ] || node tools/compare/original.js $out/page "${new[@]}"
cargo build --profile quick -q -p native
# each on its own: the number of samples and the size of the clouds count only for the first picture of a run
for s in "${shots[@]}"; do VK_DRIVER_FILES=$icd "${CARGO_TARGET_DIR:-target}/quick/native" $out/rust "$s"; done
for s in "${shots[@]}"; do
  n=${s%%:*}
  echo "$n $(python3 tools/compare/diff.py $out/page/$n.png $out/rust/$n.png $out/$n.png)"
done
