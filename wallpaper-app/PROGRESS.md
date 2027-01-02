# Wallpaper app: progress

Ready to build and try: **yes**, with twelve scenes (archipelago, overgrown yard, cube of sea, unfinished city, windy hill, brutalist city, tabletop city, six forests, rolling dunes, castaway cove, Strada bianca, poolrooms) and a test scene. In an Android 14 emulator every scene draws and the checks below pass (the six forests and the poolrooms came later, and what was tried with them is under "Done"; castaway cove and Strada bianca have only drawn on a computer; check 7 was made with some of the scenes); the main ones pass on Android 17 too (the archipelago session's runs, `archipelago/WALLPAPER-APP-TEST.md`). Changes the scenes got after e5e17b3 have only been checked on a computer.

## Needs a person
- **The wallpaper's manners on a real phone** (README, "As a wallpaper"), such as a Galaxy Fold 7. In an Android 17 emulator the windy hill kept one place on the home screen and another on the lock screen, went from one to the other and back, and used no processor time behind another app. Not seen there: the app drawer, the slow start on coming back, a warm phone, and the kept picture, which takes more than 90 frames in a row. Does Samsung's launcher send `onZoomChanged` for its drawer, and does its wallpaper screen let one pick home or lock and keep the settings apart? Does the change of resolution show when the drawer closes, and does a scene that is too slow settle at fewer pixels without going back and forth? Does unlocking stutter with one scene on both screens? Does the last picture show at the first start after a restart, on both of the Fold's displays?
- **A real phone.** The speed is known (below), warmth, battery and memory are not. Does the brutalist city start now, and does "ready in" get shorter from the second benchmark on? Setting a wallpaper several times in a row is worth trying, because an emulator's graphics driver once stopped there.
- **Ray tracing and GSR 2 on a real phone**, in the brutalist city and the tabletop city. The Adreno 830 offers both. In the brutalist city rays took about a second a frame there, because its compiler gets `unpack4xU8` wrong when the result is an index. Without that, a frame takes 60 ms on a warm phone, against 27 without rays. GSR 2 saves next to nothing (its `PROGRESS.md` has the numbers). The tabletop city has not been measured. Do they look right? The same goes for **baked light**, which is meant to cost hardly more than neither: compare "Show the speed" with it on and off, a few minutes after it was switched on. If a scene stops, its page should say that the extra is switched off again.
- **Hands on a real phone and a game controller.** Every scene can be controlled by hand (README), but only an emulator's fingers and test pictures have tried it. Is a drag too quick or too slow, does the thumb stick lie well, does a swipe from the edge still lead back?
- An app signed on another computer has another key (`android/test.keystore`), and has to be uninstalled first.

## Build and try it

```sh
export ANDROID_HOME=/root/android/sdk         # NDK, build-tools and platform 36
cd wallpaper-app
android/build.py x86_64 --quick --test        # makes out/scenes-x86_64-quick.apk
adb install -r out/scenes-x86_64-quick.apk
adb shell am start -n us.alumino.everpane/app.scenes.Main
```

Worth checking, with `adb logcat -s scenes AndroidRuntime DEBUG` open:
1. The picker shows a card for each scene. Tapping one opens the scene, playing, with its settings in the common controls.
2. Time of day, detail, water color and speed change the picture. A tap on the scene puts the controls aside, and the last one used stays at hand and leads back. A drag on the scene turns the view, two fingers zoom, and where one can walk a thumb at the lower left brings up a stick; where one can fly there are buttons for up and down.
3. **Set as wallpaper** opens Android's preview. After setting it, home and lock screen show it, and the card in the picker has a tick.
4. The settings gear in Android's preview opens the same scene page.
5. With another app in front, the `scene` threads use no processor time.
6. `adb emu sensor set acceleration 5:8:0` tips the water of the test scene and of the cube of sea on the home screen.
7. **Show the speed** puts the numbers over every scene, and **Benchmark** compares detail levels, times of day, one setting's choices or every scene.
8. Turning the screen, and leaving and coming back quickly while it loads, do no harm.
9. **Ray tracing** and **GSR 2** in both cities: the scene is made again with each switch, goes on where it was, and the preview and the wallpaper follow. Where the graphics chip can't trace rays, that switch is grey and says why. `adb shell am force-stop us.alumino.everpane` within five seconds of switching one on stands for a driver that fails: the page then says that it is switched off again, and it is.

In an emulator on a Mac no scene starts: its Vulkan driver says itself that it is not certified, so wgpu hides it. To try the app there, set `flags` in `adapter/driver.rs` to `InstanceFlags::ALLOW_UNDERLYING_NONCOMPLIANT_ADAPTER` for the time being, start the emulator with `-gpu host`, and take a system image of Android 17 (API 37.1; 37.0 has no working Vulkan there). It can't trace rays.

Results and errors: please put them in `archipelago/WALLPAPER-APP-TEST.md`, with the first lines of any crash.

## Done
- `INTERFACE.md`: the calls, one struct of inputs.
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

- Castaway cove, the tropical seaside, is in. Drawn on a computer through the same calls: every view, the way between them, day and night, home screens, tilt, hands, shares of the pixels, HDR, and being made again for another quality. It compiles for Android, but has not run there.
- Strada bianca, the Italian countryside, is in. Drawn on a computer through the same calls: several places, the ride, home screens, tilt, hands, all three qualities, and being made again. It compiles for Android, but has not run there, and has not been built for a Mac.
- The poolrooms are in. Drawn on a computer through the same calls: strolling and pictures, home screens, tilt, hands, shares of the pixels, HDR, and being made again for another quality. In an Android 14 emulator, in an app with only this scene: the picker, its page with the drawer, a drag that turns the view, set as wallpaper, taps on the home screen, the screen off and on, and the app updated and ended while it is the wallpaper. The other checks above were not made there.
- The whole app is built on GitHub after each change on `main`: an app to try, and a bundle for Google Play (README, "Build"). Nothing is published from there.
- Kept shaders, a second try for a shader that a driver refuses, and the real reason when a scene does not start (README, "When a scene does not start, or lacks something"). ABI 3. Software drivers keep nothing, so how much time it saves only a phone can tell.
- A scene can add a comparison of its own to the benchmark, of the parts of its ray tracing (`benchmark` in `INTERFACE.md`).
- The archipelago draws less on a slow or hot phone, as some other scenes do.
- A trial on a Mac (`macos/`): the same scene libraries and drawing thread, on Metal. Every scene runs.
- Rays and GSR 2 in the brutalist city and the tabletop city, with a switch for each on the Mac and on Android. ABI 4: a scene is opened with the extras that are switched on, and says which of them the graphics chip can do.
- A driver that fails at an extra takes it back: see "Ray tracing, baked light and GSR 2" in the README. With both on, rays go first. Tried in an Android 17 emulator on a Mac with an app that is ended at once, with one that is ended or updated after 14 seconds, which takes nothing back, and with a driver that stops the app after 20 frames while the scene is the wallpaper. That made one crash; the wallpaper stayed and went on without the extra. A graphics device that is only lost makes no crash: tried after 40 and after 400 frames, with the page open and with just the wallpaper.
- In the same emulator: both switches in both cities, the license, the numbers on screen, the benchmark, preview and wallpaper with GSR 2, and points 1, 3 (but for the lock screen) and 8 above. It can't trace rays, so their switch is grey there. How it looks and works on a phone that can was tried with an app that only said so.
- Rays took the way through Vulkan (`adapter/driver.rs`) for the first time, on a Mac with Mesa's software driver. Both cities come out as they do on Metal; what went wrong before is in their notes. That driver takes fewer triangles than wgpu asks for, so the app does not offer rays on it. To try that, lower `max_blas_primitive_count` in `limits_for_rays` for the time being.
- The time that the graphics chip spends on a frame is right on Apple's chips, too: they can only read the clock where a pass ends, and the readings are fetched once the frame is done.
- Hands: fingers, mouse, keys and game controllers mean the same in every scene, on the web, on Android and on the Mac. What they mean is worked out in `../controls`, and each scene gets it as `Moves` (INTERFACE.md). ABI 5. The wallpaper itself gets none of it.
- The common controls of `../controls` for every scene, as on the web pages; the drawer is only for phones without a usable WebView. `controls/tests/app.test.mjs` goes through all of them with a made-up phone. The Mac has them, too, and `scenes controls` presses each of them there.
- MetalFX and HDR on the Mac, with a switch for each (`macos/README.md`). ABI 6. Since then Android's app has HDR as well, see below.
- Whoever switches rays, GSR 2 or MetalFX in one of the two cities keeps the view and everything in it, to compare. ABI 7. `tools/pictures.py` can switch on the way (`then=1`): from the air, on foot and on a round trip the pictures before and after show the same.
- Manners of a wallpaper: still at first and then by and by up to speed, less work behind the drawer and on a warm phone, settings for home and lock screen, one copy of a scene for both, and the last picture while it loads. ABI 8, for that picture.
- The app alone judges whether the phone keeps up, and tells each scene how much to draw; `dt` is only time. ABI 8: `share` and `native` in place of `rate` and `resolution`, and a call `scale`. Scenes used to work it out from `dt`, each in its own way, and took frames that the app left out on purpose for a slow phone.
- A choice of resolution and of up to as many frames a second as the screen shows. Every scene follows the resolution now.
- HDR in Android's app, with a switch (README, "HDR"). In an Android 17 emulator, whose screen has no HDR, so the switch was forced on there: Android gets the window in linear extended sRGB, white and all colors look the same as without, and a start that fails switches it off again. **Nobody has seen it brighter than white on a phone yet.** Live wallpapers can't have it; the README says why.
- Baked light in the brutalist city and the tabletop city, with a switch on the Mac and on Android that makes way for ray tracing and the other way round. ABI 9. The Mac's part and Android's Java have only been compiled, against Apple's target and Android 16's classes: nobody has pressed the switch on a device yet.
- One scene can draw for several windows, cut to the shape of each, for the displays of a Mac (`macos/extension/README.md`). ABI 10: a call `also`. Android never makes it, and there it has only been compiled.
- The drawing thread can close a scene that is at rest while somebody else shows its last picture, and load it again when it has to move (`Player::doze`). Only the Mac does that so far.
- The Mac has an app (`macos/README.md`): all scenes, the common controls, the benchmark, and settings that are saved for the wallpaper, which it brings along.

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
- Try castaway cove (`tropical-seaside`) and Strada bianca (`italian-countryside`) in an emulator, then them and the poolrooms on a phone, and add all three to the table above.

## Blocked
- Cloud sessions have no KVM. An emulator runs there all the same, slowly: `ANDROID_I_WANT_MY_TCG=yes emulator -avd NAME -accel off -gpu swiftshader -no-window -no-snapshot -cores 4`, with Android 14's `default` image for x86_64 and a screen of 432 x 960. It is up after 5 to 6 minutes. `adb shell settings put global hide_error_dialogs 1` keeps away the complaints that apps do not respond, and `adb exec-out screencap -p` shows what it draws. Some sessions can't reach dl.google.com for the SDK.

## Choices made
- A scene that does not compile stops the build, now that all of them are in: an app without it would take that wallpaper off the phone when it is installed. `--skip-broken` leaves it out with a warning, as was usual while scenes were being ported.
- One native library per scene, so each brings its own wgpu. The shell talks to them through a small C table (`adapter/abi.rs`). Cost: roughly 3 to 6 MB of wgpu per scene.
- One wallpaper service per scene, so Android's picker lists each by name, and home and lock screen can differ.
- 30 frames a second unless 60 or the screen's highest is chosen; 20 on battery saver or when the phone is hot. Sensors run only while a scene that uses them is on show.
- Android 11 or later, Vulkan 1.1 or later.

## Held off, with reasons
- Guessing the home screen page from swipes, for launchers that do not send it: it would drift out of step with the real page.
- Sharing one wgpu among scenes: smaller, but ties every port to one version.
