# Wallpaper app: progress

Ready to build and try in an emulator: **yes** (first version, with the test scene, the archipelago, the overgrown yard, the cube of sea, the unfinished city and the windy hill). On the emulator (the archipelago session's run) the picker, the archipelago, its settings and setting it as wallpaper work, and behind another app it uses next to no processor time. Lock screen, tilt, the settings gear and turning the screen are still being tried. The other scenes have not been tried on Android.

## Build and try it

```sh
export ANDROID_HOME=/root/android/sdk         # NDK, build-tools and platform 36
cd wallpaper-app
android/build.py x86_64 --quick --test        # makes out/scenes-x86_64-quick.apk
adb install -r out/scenes-x86_64-quick.apk
adb shell am start -n app.scenes/.Main
```

Worth checking, with `adb logcat -s scenes AndroidRuntime DEBUG` open:
1. The picker shows a card for each scene. Tapping one opens the scene, playing, with its settings below.
2. Time of day, detail, water color and speed change the picture. A tap hides the settings.
3. **Set as wallpaper** opens Android's preview. After setting it, home and lock screen show it, and the card in the picker has a tick.
4. The settings gear in Android's preview opens the same scene page.
5. With another app in front, the `scene` threads use no processor time.
6. `adb emu sensor set acceleration 5:8:0` tips the water of the test scene and of the cube of sea on the home screen.
7. Turning the screen, and leaving and coming back quickly while it loads, do no harm.

Results and errors: please put them in `archipelago/WALLPAPER-APP-TEST.md`, with the first lines of any crash.

## Done
- `INTERFACE.md`: three calls, one struct of inputs.
- The adapter, the drawing thread with its tests, the picker, the scene page, one wallpaper service per scene, and the build.
- Fixed after the archipelago session read the code: a lost graphics device or a late graphics error now makes the scene again instead of ending the app, and one that keeps failing is tried ever more rarely; a lost surface is replaced; a null window is no longer released; `CARGO_TARGET_DIR` works.
- Low detail draws the archipelago's clouds every other frame.
- Checked without Android: the drawing thread against a pretend scene and the test scene (12 tests), a scene that causes a graphics error, the resources and Java against Android's own framework.

- The archipelago, the overgrown yard (`shipping-yard`), the cube of sea, the unfinished city and the windy hill are in, and draw on a computer through the same calls the app makes.

## Next
- Run it in an emulator, fix what shows.
- Add the other scenes as their ports finish.

## Blocked
- This session's computer may not reach dl.google.com, so it has no NDK, SDK or emulator. Builds and emulator runs happen in the archipelago session.

## Choices made
- A scene that does not compile at the moment is left out of the build with a warning, so one port in the middle of a change cannot stop the app.
- One native library per scene, so each brings its own wgpu. The shell talks to them through a small C table (`adapter/abi.rs`). Cost: roughly 3 to 6 MB of wgpu per scene.
- One wallpaper service per scene, so Android's picker lists each by name, and home and lock screen can differ.
- 30 frames a second unless 60 is chosen; 20 on battery saver or when the phone is hot. Sensors run only while a scene that uses them is on show.
- Android 11 or later, Vulkan 1.1 or later.

## Held off, with reasons
- Guessing the home screen page from swipes, for launchers that do not send it: it would drift out of step with the real page.
- Sharing one wgpu among scenes: smaller, but ties every port to one version.
