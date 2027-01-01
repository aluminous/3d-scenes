#!/bin/bash
# macos/extension/install.sh: puts the trial into ~/Applications and tells the system of it. Does not choose it as the wallpaper: that is for System Settings.
#   --remove   takes it away again. Choose another wallpaper first.
set -e
cd "$(dirname "$0")/../.."
name="Scenes trial.app" id=us.alumino.everpane.trial.wallpaper
from="$PWD/out/extension/$name" to="$HOME/Applications/$name"
register=/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister
if [ -d "$to" ]; then
  pluginkit -r "$to/Contents/Extensions/ScenesWallpaper.appex" || true
  "$register" -u "$to" || true
  rm -rf "$to"
fi
if [ "$1" != --remove ]; then
  [ -d "$from" ] || { echo "Run macos/extension/build.sh first."; exit 1; }
  mkdir -p "$HOME/Applications"
  cp -R "$from" "$to"
  "$register" -u "$from" 2> /dev/null || true # or the system may start the copy in the build folder
  "$register" -f -R "$to"
  pluginkit -a "$to/Contents/Extensions/ScenesWallpaper.appex"
fi
if pkill -x ScenesWallpaper; then echo "If one of the scenes is the wallpaper now, it stays blank until: killall WallpaperAgent"; fi # a process of the copy from before
pluginkit -mAv -p com.apple.wallpaper | grep "$id" || echo "The system knows no copy."
