#!/bin/bash
# Pictures of the page and of the Rust scene with the same software driver, and how far they differ.
#   tools/compare/compare.sh [name:key=value,.. ...]     without any: all nine places; `settings`: 24 other pictures
# Pictures go to out/compare/{page,rust}, and side by side to out/compare. The page's are kept: delete them after changing parts/.
# DRIVER=lavapipe (the default) or swiftshader, the one that comes with Chromium. Both sides must use the same one, or their times
# say nothing: here `chromium` is a wrapper that takes a faster SwiftShader if it is not told otherwise.
# BIN: a program to use instead of building `native`, to go on with the code meanwhile.
set -e
cd "$(dirname "$0")/../.."
shots=("$@")
[ $# -gt 0 ] || for i in 0 1 2 3 4 5 6 7 8; do shots+=("place$i:place=$i,size=960x540"); done
if [ "$1" = settings ]; then
  shots=()
  while read -r s; do
    [[ $s = *size=* ]] || s+=,size=480x270
    shots+=("b_$s,clouds=1024")
  done <<END
hour0:place=0,hour=0
hour5:place=1,hour=.5
hour7:place=3,hour=.72
hour10:place=8,hour=1
layer1:place=2,layer=1
layer2:place=2,layer=2
layer3:place=2,layer=3
layer4:place=2,layer=4
look5:place=5,look=3/0.25
look7:place=7,look=1.2/-0.3
zoom:place=4,zoom=2.5
tall1:place=1,size=270x480
tall8:place=8,size=270x480
single:place=0,samples=1
thin:place=0,blades=.3
calm:place=5,wind=0,travelled=12,time=333
storm:place=6,wind=1,travelled=900,time=100,turned=.2
fly1:place=1,go=6,step=2.5
fly2:place=6,go=8,step=3
fly3:place=0,go=3,step=20
soar:place=6,walk=1/1,step=5
walk:place=2,walk=1/0,step=4
walk2:place=8,walk=0/-1,step=3
walk3:place=8,walk=1/1,step=6
END
fi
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
[ -n "$BIN" ] || cargo build --profile quick -q -p native
BIN=${BIN:-${CARGO_TARGET_DIR:-target}/quick/native}
# each on its own: the number of samples and the size of the clouds count only for the first picture of a run.
# Without starlings and mist, which the page does not have
for s in "${shots[@]}"; do VK_DRIVER_FILES=$icd "$BIN" $out/rust "$s,birds=0,mist=0"; done
for s in "${shots[@]}"; do
  n=${s%%:*}
  echo "$n $(python3 tools/compare/diff.py $out/page/$n.png $out/rust/$n.png $out/$n.png)"
done
