#!/bin/bash
# macos/extension/build.sh [scene ...]: makes out/extension/Everpane.app with the wallpaper extension in it, and all scenes, unless some are named.
# Needs Rust and Xcode's command line tools, for macOS 27 on Apple silicon. Signed for this Mac only. What to do with it is in README.md.
#   --check   also runs the extension's parts by themselves, without touching the wallpaper; pictures go to out/extension
set -e
cd "$(dirname "$0")/../.."
check=; [ "$1" != --check ] || { check=1; shift; }
[ $# -gt 0 ] || set -- $(ls scenes | grep -vx test)
here=macos/extension out=out/extension profile=${PROFILE:-release} target=arm64-apple-macos27.0
crates=(-p scenes-host); for s in "$@"; do crates+=(-p "scene-$s"); done
cargo build --profile "$profile" "${crates[@]}"
built=${CARGO_TARGET_DIR:-target}/$profile app=$out/Everpane.app
ext="$app/Contents/Extensions/EverpaneScenes.appex"

fill() { # a bundle's Contents, with the scenes
  mkdir -p "$1/MacOS" "$1/Resources" "$1/Frameworks"
  for s in "${scenes[@]}"; do
    cp "$built/libscene_${s//-/_}.dylib" "$1/Frameworks/$s.dylib"
    f="scenes/$s"; [ -f "$f/wallpaper/scene.json" ] || f="../$s"
    cp "$f/wallpaper/scene.json" "$1/Resources/$s.json"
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
mkdir -p "$app/Contents/MacOS"
"${swift[@]}" -module-name EverpaneScenes "${parts[@]}" "${link[@]}" -Xlinker -e -Xlinker _NSExtensionMain -o "$ext/Contents/MacOS/EverpaneScenes" &
swiftc -O -swift-version 5 -target $target -parse-as-library $here/App.swift -o "$app/Contents/MacOS/Everpane" &
if [ $check ]; then
  fill "$out/Check.app/Contents"
  cp $here/App.plist "$out/Check.app/Contents/Info.plist"
  plutil -replace CFBundleExecutable -string Check "$out/Check.app/Contents/Info.plist"
  plutil -replace CFBundleIdentifier -string us.alumino.everpane.check "$out/Check.app/Contents/Info.plist"
  "${swift[@]}" -D CHECK -module-name EverpaneScenes "${parts[@]}" $here/Check.swift "${link[@]}" -o "$out/Check.app/Contents/MacOS/Check" &
fi
for job in $(jobs -p); do wait "$job"; done
cp $here/Info.plist "$ext/Contents/Info.plist"
cp $here/App.plist "$app/Contents/Info.plist"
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
  some rest # these mostly wait
  grep -h plugged "$out"/plugs-*.txt
  grep -hE "stays|display|still|comes back|moved again|after each|locked|motion|layers" "$out"/rest-*.txt
  exit $bad
fi
