# Above the archipelago: progress

## Needs a person
- **Speed on a real phone.** Everything here was checked on software renderers. (Earlier versions of the engine were timed on the phone: about level with the page.) They show whether the picture is right, but not how fast a phone draws it. The speed test page holds the new engine beside the old page, and the engine with half-precision shaders beside that. It takes a bit over a minute.
- **Which Android app to keep.** `android/` was a first test. The shared app in `wallpaper-app/` now does the same and more (see "Choices made").

## Done
- The scene, its engine, the web version, the speed test and a first Android wallpaper app are in this folder. Build output and the signing key are not.
- The engine fits the shared wallpaper app: the adapter in `wallpaper-app/scenes/archipelago` drives it as it is.
- Code review of the engine and of the Android app, each by a reviewer who had not seen the code before. No difference in the picture and no lasting leak found. The clear-cut findings are fixed.
- Less work per frame for the same picture:
  - one pass instead of three for sharpening clouds and ground and putting them together
  - a quarter of the shadow map's memory traffic per frame
  - one weather lookup less per step through a cloud
  - lamps drawn with four corners instead of six
  - the brush filter keeps its samples in a few variables instead of arrays
- An experiment for the phone to judge: the heaviest shaders (clouds, ground, blending, brush filter) also in half precision, which WebGPU and Vulkan offer and WebGL does not. A small tool makes them from the normal ones (`tools/halve`). The picture is the same to the eye in seven views from morning to night, squalls and high detail included: 0.15 to 0.45 of 255 apart on average, mostly along cloud edges. They are left out of every build but the speed test's, which has a bar for them. If a phone shows no gain, delete the tool, the `*.half.wgsl` files and the `half` feature.
- `Scene::thrift`, off by default: draws the clouds, the dearest part, every other frame. A little softer while things move.

## Next
- The shared app passes its checklist in emulators with Android 14 and 17 (`WALLPAPER-APP-TEST.md`). Look again when that app changes.
- When the phone has run the speed test: turn half precision on everywhere, or take it out.

## Choices made
- The page stays the only source of the shaders, so speed work on them changes the page here too. The live page is still the version before that; they look the same.
- `android/` got its review fixes but no new features, because the shared app already has them: it does not wait for a scene to load when it closes, shows a color meanwhile, and slows down on battery saver or heat.
- The Android apps stay targeted at Android 16 and run on 11 and up. A higher target changes nothing in what can be drawn: that comes from the graphics driver. Android 17 brings nothing new for wallpapers.

## Tried and dropped
- Preparing the shader programs side by side on several threads: no faster (14.6 s against 15.2 s on a software renderer), and it would have put threads into the engine.
- Drawing ground and trees in one pass, which would save a phone some memory traffic: the trees read the shade the ground pass has just written.

## Held off, with reasons
- **Two things Android 16 offers**, for later: wallpapers that carry their own description (own settings for home and lock screen), and a reading of how much room the graphics chip has left, to lower the detail before the phone gets warm.
- **Refreshing the weather map every 16th frame instead of every 4th** when there are no squalls. Saves well under 1% of a frame, and adds a second rhythm to keep right.
- **Browser code in the engine** (waiting, and filling in smaller texture copies on WebGL). Moving it to `web/` needs a hook of its own for about 30 lines.
- **Graphics device lost while a scene loads.** wgpu ends the process in that case. Catching it means unwinding through wgpu, for a moment of a second or two after the start.
