#!/bin/bash
# macos/app.sh [scene ...]: makes out/app/Everpane.app, with its window, the wallpaper extension and all scenes, unless some are named.
# Needs Rust and Xcode's command line tools, for macOS 27 on Apple silicon. Signed for this Mac only. What to do with it is in README.md.
#   --check   also runs the extension's parts by themselves, without touching the wallpaper; pictures go to out/app
set -e
cd "$(dirname "$0")/.."
check=; [ "$1" != --check ] || { check=1; shift; }
[ $# -gt 0 ] || set -- $(ls scenes | grep -vx test)
here=macos/extension out=out/app profile=${PROFILE:-release} target=arm64-apple-macos27.0
crates=(-p scenes-macos -p scenes-host); for s in "$@"; do crates+=(-p "scene-$s"); done
cargo build --profile "$profile" "${crates[@]}"
built=${CARGO_TARGET_DIR:-target}/$profile app=$out/Everpane.app
ext="$app/Contents/Extensions/EverpaneScenes.appex"

fill() { # a bundle's Contents, with the scenes. Everpane.app takes them from its extension, so that they are there only once
  mkdir -p "$1/MacOS" "$1/Resources" "$1/Frameworks"
  for s in "${scenes[@]}"; do
    cp "$built/libscene_${s//-/_}.dylib" "$1/Frameworks/$s.dylib"
    f="scenes/$s"; [ -f "$f/wallpaper/scene.json" ] || f="../$s"
    python3 tools/inline.py "$f/wallpaper/scene.json" > "$1/Resources/$s.json"
    # the middle of the phone's picture, in the shape of a tile
    sips -s format jpeg -s formatOptions 90 -c 338 540 "$f/wallpaper/thumb.webp" --out "$1/Resources/$s.jpg" > /dev/null
    codesign --force --sign - "$1/Frameworks/$s.dylib"
  done
  # GSR 2 has a license that comes along with every copy of it
  cp ../tabletop-city/core/src/shaders/lens/gsr2-license.txt "$1/Resources/"
}
swift=(swiftc -O -swift-version 5 -target $target -parse-as-library -import-objc-header $here/host.h)
parts=($here/Private.swift $here/Tiles.swift $here/Pictures.swift $here/Surfaces.swift $here/Agent.swift)
link=("$built/libscenes_host.a" -framework Metal -framework QuartzCore -framework IOSurface -framework ExtensionFoundation)
scenes=("$@")

rm -rf "$out"
fill "$ext/Contents"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$built/scenes-macos" "$app/Contents/MacOS/Everpane"
python3 tools/panel.py --script=macos/src/phone.js --style=macos/src/window.css > "$app/Contents/Resources/panel.html" # the controls
cp macos/src/grid.html macos/src/bench.html "$app/Contents/Resources/"
for s in "${scenes[@]}"; do f="scenes/$s"; [ -f "$f/wallpaper/thumb.webp" ] || f="../$s"; cp "$f/wallpaper/thumb.webp" "$app/Contents/Resources/$s.webp"; done
# the icon, with the margin that the others have on a Mac: 824 of 1024
set_="$out/Everpane.iconset"; mkdir "$set_"
sed 's/viewBox="18 18 72 72"/viewBox="9.262 9.262 89.476 89.476"/' brand/icon.svg > "$out/icon.svg"
for n in 16 32 128 256 512; do
  sips -s format png -z $n $n "$out/icon.svg" --out "$set_/icon_${n}x$n.png" > /dev/null
  sips -s format png -z $((2 * n)) $((2 * n)) "$out/icon.svg" --out "$set_/icon_${n}x$n@2x.png" > /dev/null
done
iconutil -c icns "$set_" -o "$app/Contents/Resources/Everpane.icns"
rm -r "$set_" "$out/icon.svg"
"${swift[@]}" -module-name EverpaneScenes "${parts[@]}" "${link[@]}" -Xlinker -e -Xlinker _NSExtensionMain -o "$ext/Contents/MacOS/EverpaneScenes" &
if [ $check ]; then
  fill "$out/Check.app/Contents"
  cp macos/App.plist "$out/Check.app/Contents/Info.plist"
  plutil -replace CFBundleExecutable -string Check "$out/Check.app/Contents/Info.plist"
  plutil -replace CFBundleIdentifier -string us.alumino.everpane.check "$out/Check.app/Contents/Info.plist"
  "${swift[@]}" -D CHECK -module-name EverpaneScenes "${parts[@]}" $here/Check.swift "${link[@]}" -o "$out/Check.app/Contents/MacOS/Check" &
fi
for job in $(jobs -p); do wait "$job"; done
cp $here/Info.plist "$ext/Contents/Info.plist"
cp macos/App.plist "$app/Contents/Info.plist"
codesign --force --sign - --entitlements $here/Wallpaper.entitlements "$ext"
codesign --force --sign - "$app"
echo "$app"
if [ $check ]; then
  me="$out/Check.app/Contents/MacOS/Check" bad=0
  some() { printf '%s\n' "${scenes[@]}" | xargs -P 3 -I {} sh -c '"$0" "--$1" "$2" "$3" > "$3/$1-$2.txt" 2>&1' "$me" "$1" {} "$out" || bad=1; } # three at a time
  "$me" "$out" || bad=1
  some choices # only memory counts here
  grep -h choices "$out"/choices-*.txt
  # one after the other, as they also count frames
  for s in "$@"; do "$me" --displays "$s" "$out" | grep -E "display|middle|still|seen" || true; [ "${PIPESTATUS[0]}" = 0 ] || bad=1; done
  some plugs
  some settings
  some rest # these mostly wait
  grep -h plugged "$out"/plugs-*.txt
  grep -hE "^(ok|FAILED) +[a-z-]+: " "$out"/settings-*.txt
  grep -hE "stays|display|still|comes back|moved again|after each|locked|motion|layers" "$out"/rest-*.txt
  exit $bad
fi
