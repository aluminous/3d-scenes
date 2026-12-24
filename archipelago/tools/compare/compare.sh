#!/bin/bash
# compare.sh view [out-dir]: draws one of the views in views.txt with the web page and with the engine, and says how far apart they are.
# Needs `cargo build --release -p native`, playwright, Python with Pillow and numpy, and a Vulkan driver.
# Point VK_DRIVER_FILES at a software driver, such as the SwiftShader that comes with Chromium, to use the same one for both.
set -e
cd "$(dirname "$0")"; OUT=${2:-../../out/compare}; mkdir -p "$OUT"
read -r n w h l hr sq p d plan < <(grep "^$1 " views.txt)
N=${CARGO_TARGET_DIR:-../../target}/${PROFILE:-release}/native
node page.js "$(cd ../..; pwd)/index.html" $w $h $l $hr $sq $p $d $plan "$OUT/$n-page.png" & "$N" $w $h $l $hr $sq $p $d $plan "$OUT/$n-engine.png" & wait
python3 diff.py "$OUT/$n-page.png" "$OUT/$n-engine.png" "$OUT/$n-difference.png"
