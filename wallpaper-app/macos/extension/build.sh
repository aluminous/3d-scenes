#!/bin/bash
# macos/extension/build.sh [scene ...]: makes "out/extension/Scenes trial.app" with the wallpaper extension in it. The windy hill and the cube of sea, unless others are named.
# Needs Rust and Xcode's command line tools, for macOS 27 on Apple silicon. Signed for this Mac only. What to do with it is in README.md.
#   --check   also runs the extension's parts by themselves, without touching the wallpaper; pictures go to out/extension
set -e
cd "$(dirname "$0")/../.."
check=; [ "$1" != --check ] || { check=1; shift; }
[ $# -gt 0 ] || set -- windy-hill cube-of-sea
here=macos/extension out=out/extension profile=${PROFILE:-release} target=arm64-apple-macos27.0
crates=(-p scenes-host); for s in "$@"; do crates+=(-p "scene-$s"); done
cargo build --profile "$profile" "${crates[@]}"
built=${CARGO_TARGET_DIR:-target}/$profile app="$out/Scenes trial.app"
ext="$app/Contents/Extensions/ScenesWallpaper.appex"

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
}
swift=(swiftc -O -swift-version 5 -target $target -parse-as-library -import-objc-header $here/host.h)
parts=($here/Private.swift $here/Tiles.swift $here/Pictures.swift $here/Surfaces.swift $here/Agent.swift)
link=("$built/libscenes_host.a" -framework Metal -framework QuartzCore -framework IOSurface -framework ExtensionFoundation)
scenes=("$@")

rm -rf "$out"
fill "$ext/Contents"
mkdir -p "$app/Contents/MacOS"
"${swift[@]}" -module-name ScenesWallpaper "${parts[@]}" "${link[@]}" -Xlinker -e -Xlinker _NSExtensionMain -o "$ext/Contents/MacOS/ScenesWallpaper" &
swiftc -O -swift-version 5 -target $target -parse-as-library $here/App.swift -o "$app/Contents/MacOS/Scenes" &
if [ $check ]; then
  fill "$out/Check.app/Contents"
  cp $here/App.plist "$out/Check.app/Contents/Info.plist"
  plutil -replace CFBundleExecutable -string Check "$out/Check.app/Contents/Info.plist"
  plutil -replace CFBundleIdentifier -string us.alumino.everpane.trial.check "$out/Check.app/Contents/Info.plist"
  "${swift[@]}" -D CHECK -module-name ScenesWallpaper "${parts[@]}" $here/Check.swift "${link[@]}" -o "$out/Check.app/Contents/MacOS/Check" &
fi
for job in $(jobs -p); do wait "$job"; done
cp $here/Info.plist "$ext/Contents/Info.plist"
cp $here/App.plist "$app/Contents/Info.plist"
codesign --force --sign - --entitlements $here/Wallpaper.entitlements "$ext"
codesign --force --sign - "$app"
echo "$app"
if [ $check ]; then
  me="$out/Check.app/Contents/MacOS/Check" bad=0
  "$me" "$out" || bad=1
  # at once, since only memory counts here
  jobs=(); for s in "$@" metal-test; do "$me" --choices "$s" > "$out/choices-$s.txt" 2>&1 & jobs+=($!); done
  for job in "${jobs[@]}"; do wait "$job" || bad=1; done
  grep -h choices "$out"/choices-*.txt
  # one after the other, as they also count frames
  for s in "$@"; do "$me" --displays "$s" "$out" | grep -E "display|middle|still|plugged|seen" || true; [ "${PIPESTATUS[0]}" = 0 ] || bad=1; done
  # at once: these mostly wait
  jobs=(); for s in "$@"; do "$me" --rest "$s" "$out" > "$out/rest-$s.txt" 2>&1 & jobs+=($!); done
  for job in "${jobs[@]}"; do wait "$job" || bad=1; done
  grep -hE "stays|display|still|comes back|moved again|after each|locked|motion" "$out"/rest-*.txt
  exit $bad
fi
