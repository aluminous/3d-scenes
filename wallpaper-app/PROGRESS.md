# Wallpaper app: progress

Ready to build and try: **yes**, with eight scenes (archipelago, overgrown yard, cube of sea, unfinished city, windy hill, brutalist city, tabletop city, six forests) and a test scene. In an Android 14 emulator every scene draws and the checks below pass (the six forests came later, and what was tried with them is under "Done"; check 7 was made with some of the scenes); the main ones pass on Android 17 too (the archipelago session's runs, `archipelago/WALLPAPER-APP-TEST.md`). Changes the scenes got after e5e17b3 have only been checked on a computer.

## Needs a person
- **A real phone.** The speed is known (below), warmth, battery and memory are not. Does the brutalist city start now, and does "ready in" get shorter from the second benchmark on? Setting a wallpaper several times in a row is worth trying, because an emulator's graphics driver once stopped there.

## Build and try it

```sh
export ANDROID_HOME=/root/android/sdk         # NDK, build-tools and platform 36
cd wallpaper-app
android/build.py x86_64 --quick --test        # makes out/scenes-x86_64-quick.apk
adb install -r out/scenes-x86_64-quick.apk
adb shell am start -n app.scenes/.Main
```

Worth checking, with `adb logcat -s scenes AndroidRuntime DEBUG` open:
1. The picker shows a card for each scene. Tapping one opens the scene, playing, with its settings in a drawer.
2. Time of day, detail, water color and speed change the picture. The drawer closes with a pull down or a tap on its handle, and leaves a small icon that opens it by tap or pull. A tap on the scene does nothing to it.
3. **Set as wallpaper** opens Android's preview. After setting it, home and lock screen show it, and the card in the picker has a tick.
4. The settings gear in Android's preview opens the same scene page.
5. With another app in front, the `scene` threads use no processor time.
6. `adb emu sensor set acceleration 5:8:0` tips the water of the test scene and of the cube of sea on the home screen.
7. **Show the speed** puts the numbers over every scene, and **Benchmark** compares detail levels, times of day, one setting's choices or every scene.
8. Turning the screen, and leaving and coming back quickly while it loads, do no harm.

Results and errors: please put them in `archipelago/WALLPAPER-APP-TEST.md`, with the first lines of any crash.

## Done
- `INTERFACE.md`: three calls, one struct of inputs.
- The adapter, the drawing thread with its tests, the picker, the scene page, one wallpaper service per scene, and the build.
- Fixed after the archipelago session read the code: a lost graphics device or a late graphics error now makes the scene again instead of ending the app, and one that keeps failing is tried ever more rarely; a lost surface is replaced; a null window is no longer released; `CARGO_TARGET_DIR` works.
- The settings panel moves aside for a camera cutout instead of getting narrower (found in the emulator, and right when looked at again).
- The settings panel measures the height between the system bars, so it covers the same share of the screen on Android 14 and 17 (looked at on both).
- The emulator itself stopped four times while one copy of a scene opened beside another. It looks like a fault of its graphics driver with many small blocks of memory, so on a software renderer the app now asks for large ones, and it has not stopped since. Phones keep the small ones, which take less memory: worth watching on the first real phone.
- Low detail draws the archipelago's clouds every other frame.
- Checked without Android: the drawing thread against a pretend scene and the test scene (14 tests), a scene that causes a graphics error, the resources and Java against Android's own framework.

- Speed on screen and a benchmark for every scene (README, "Measure speed"), and the settings in a drawer.
- The archipelago, the overgrown yard (`shipping-yard`), the cube of sea, the unfinished city, the windy hill, the brutalist city and the tabletop city are in, and draw on a computer through the same calls the app makes.
- The six forests are in. Drawn on a computer through the same calls, and seen on its page in an Android 14 emulator. The other checks above were not made with them, and setting them as wallpaper was not tried. The whole app for phones has 43.7 MB with them, 9.6 of which are theirs.

- Kept shaders, a second try for a shader that a driver refuses, and the real reason when a scene does not start (README, "When a scene does not start, or lacks something"). ABI 3. Software drivers keep nothing, so how much time it saves only a phone can tell.
- The archipelago draws less on a slow or hot phone, as some other scenes do.
- A trial on a Mac (`macos/`): the same scene libraries and drawing thread, on Metal. Every scene runs.
- Rays and GSR 2 in the brutalist city and the tabletop city, with a switch for each on the Mac. ABI 4: a scene is opened with the extras that are switched on, and says which of them the graphics chip can do. Android's screens have no switches yet, so nothing changes there.
- The time that the graphics chip spends on a frame is right on Apple's chips, too: they can only read the clock where a pass ends, and the readings are fetched once the frame is done.

## Speed on a phone

Adreno 830, Android 17, window 1080 x 2520, "Every scene" at medium detail, the app of f975824. Milliseconds from one finished frame to the next, as fast as it can; 33 are enough for 30 frames a second.

| Scene | Frame | Processor | Pixels | Ready in |
| --- | --- | --- | --- | --- |
| Tabletop city | 9.1 | 2.0 | 823 x 1920 | 2.0 s |
| Overgrown yard | 11.7 | 1.8 | 1080 x 2520 | 1.5 s |
| Cube of sea | 18.3 | 3.3 | 1080 x 2520 | 2.2 s |
| Six forests | 19.7 | 2.5 | 823 x 1920 | 6.8 s |
| Archipelago | 25.2 | 1.1 | 823 x 1920 | 1.3 s |
| Unfinished city | 25.7 | 2.2 | 1056 x 2463 | 0.8 s |
| Windy hill | 28.7 | 1.2 | 823 x 1920 | 3.0 s |
| Brutalist city | complete since 30e821c, no time yet | | | |

Taken from a picture of the page while turn 9 of 16 ran, so mostly from one turn each.

## Next
- Add the tropical seaside. Its scene is finished and its wallpaper calls are next in its own folder.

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
