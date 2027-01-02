#!/bin/bash
# macos/build.sh [scene ...]: makes out/macos/scenes, the program, with one library per scene next to it. All scenes, unless some are named.
# Needs Rust and Xcode's command line tools, which bring python3. PROFILE=quick builds faster, but is not for judging speed.
set -e
cd "$(dirname "$0")/.."
profile=${PROFILE:-release} out=out/macos
[ $# -gt 0 ] || set -- $(ls scenes)
crates=(); for s in "$@"; do crates+=(-p "scene-$s"); done
cargo build --profile "$profile" -p scenes-macos "${crates[@]}"
built=${CARGO_TARGET_DIR:-target}/$profile
mkdir -p $out
cp "$built/scenes-macos" $out/scenes
for s in "$@"; do
  cp "$built/libscene_${s//-/_}.dylib" "$out/$s.dylib"
  f="scenes/$s"; [ -f "$f/wallpaper/scene.json" ] || f="../$s"
  python3 tools/inline.py "$f/wallpaper/scene.json" > "$out/$s.json"
  cp "$f/wallpaper/thumb.webp" "$out/$s.webp"
done
python3 tools/panel.py --script=macos/src/phone.js --style=macos/src/window.css > $out/panel.html # the controls
cp macos/src/grid.html macos/src/bench.html $out/ # the app's other pages
# GSR 2 has a license that comes along with every copy of it
cp ../tabletop-city/core/src/shaders/lens/gsr2-license.txt $out/
du -sh $out
