#!/bin/bash
# Pictures of the page and of the Rust scene with the same software driver, and how far they differ.
#   tools/compare/compare.sh [name:key=value,.. ...]     without any: all nine places
# Pictures go to out/compare/{page,rust}, and side by side to out/compare. The page's are kept: delete them after changing parts/.
set -e
cd "$(dirname "$0")/../.."
shots=("$@")
[ $# -gt 0 ] || for i in 0 1 2 3 4 5 6 7 8; do shots+=("place$i:place=$i,size=960x540"); done
out=out/compare
mkdir -p $out/page $out/rust
bash parts/build.sh > /dev/null
new=()
for s in "${shots[@]}"; do [ -e "$out/page/${s%%:*}.png" ] || new+=("$s"); done
[ ${#new[@]} -eq 0 ] || node tools/compare/original.js $out/page "${new[@]}"
cargo build --profile quick -q -p native
# the driver that comes with the browser, so that only the scenes differ
[ -n "$VK_DRIVER_FILES" ] || export VK_DRIVER_FILES=$(ls /opt/pw-browsers/chromium-*/chrome-linux64/vk_swiftshader_icd.json | head -1)
target/quick/native $out/rust "${shots[@]}"
for s in "${shots[@]}"; do
  n=${s%%:*}
  echo "$n $(python3 tools/compare/diff.py $out/page/$n.png $out/rust/$n.png $out/$n.png)"
done
