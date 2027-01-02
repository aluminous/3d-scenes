#!/bin/bash
# macos/install.sh: puts Everpane into ~/Applications and tells the system of it. Does not choose it as the wallpaper: that is for System Settings.
#   --remove   takes it away again. Choose another wallpaper first. What was chosen in it stays in ~/Library/Application Support/us.alumino.everpane.
set -e
cd "$(dirname "$0")/.."
name=Everpane.app id=us.alumino.everpane.wallpaper
from="$PWD/out/app/$name" to="$HOME/Applications/$name"
register=/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister
if pgrep -qf "^$to/Contents/MacOS/Everpane"; then echo "Everpane is open. Quit it first."; exit 1; fi
if [ -d "$to" ]; then
  pluginkit -r "$to/Contents/Extensions/EverpaneScenes.appex" || true
  "$register" -u "$to" || true
  rm -rf "$to"
fi
if [ "$1" != --remove ]; then
  [ -d "$from" ] || { echo "Run macos/app.sh first."; exit 1; }
  mkdir -p "$HOME/Applications"
  cp -R "$from" "$to"
  "$register" -u "$from" 2> /dev/null || true # or the system may start the copy in the build folder
  "$register" -f -R "$to"
  pluginkit -a "$to/Contents/Extensions/EverpaneScenes.appex"
fi
if pkill -x EverpaneScenes; then echo "If one of the scenes is the wallpaper now, it stays blank until: killall WallpaperAgent"; fi # a process of the copy from before
pluginkit -mAv -p com.apple.wallpaper | grep "$id" || echo "The system knows no copy."
