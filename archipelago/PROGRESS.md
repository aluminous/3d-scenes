# Above the archipelago: progress

## Needs a person
- **The wallpaper on a warm phone.** The app now draws less when frames come late (below). Whether the steps can be seen, and how well they keep up, only shows on a phone in use.

- **The new web page on a phone** (`web/`). Does it look and feel like the first one, and how long does it take to start? The web site shows it now. To go back, put `"archipelago": "cp index.html \"$OUT\""` in `.github/pages/scenes.json`. Once nobody misses the first page, `index.html`, `bench/` and `tools/compare` can go.

## Done
- The new web page has everything the first one has: time, clouds, squalls, length of a day, detail (steps down by itself), looking around by finger, mouse and keys, height, pace and course of the flight (new, as in the app), other islands, full screen, hours by name in the address, no lightning and a pause at the start for those who want little motion. Stepped alike in the same browser, the two pages differ by 0.002 of 255 on average. New: it builds the scene again where it was when the browser takes the graphics device away, and tries WebGPU when WebGL does not work.
- The engine's file is 1.2 MB compressed. Built for size (`opt-level = "s"`) it would be 1.0 MB: not worth slower sums. Brotli instead of gzip is up to the server.
- The scene, its engine, the web version and the speed test are in this folder. Build output is not. The first Android app was taken out once the shared one did everything it did; it is in the history up to f6d32de.
- The engine fits the shared wallpaper app: the adapter in `wallpaper-app/scenes/archipelago` drives it as it is.
- Code review of the engine and of the first Android app, each by a reviewer who had not seen the code before. No difference in the picture and no lasting leak found. The clear-cut findings are fixed.
- Less work per frame for the same picture:
  - one pass instead of three for sharpening clouds and ground and putting them together
  - a quarter of the shadow map's memory traffic per frame
  - one weather lookup less per step through a cloud
  - lamps drawn with four corners instead of six
  - the brush filter keeps its samples in a few variables instead of arrays
- `Scene::share`, 1 by default: how sharp the picture is drawn. The surface keeps its size. The wallpaper uses it on a slow or hot phone: when frames come late for two seconds it first draws the clouds every other frame, then 85% and 72% of the sharpness along an edge, and tries more again after a while. The benchmark always measures the full picture.
- `Scene::thrift`, off by default: draws the clouds, the dearest part, every other frame. A little softer while things move.

## Speed on the phone (Adreno 830, medium, 735x1498)
| Speed test | Page before the speed work | Engine, WebGL | Engine, WebGPU | WebGPU, half precision |
|---|---|---|---|---|
| 2, even speed throughout, engine before the speed work | 23.2 ms | 22.8 ms | 25.0 ms | |
| 4, first runs | 23.3 ms | 21.6 ms | | |
| 4, after the phone slowed down | 36.0 ms | 31.3 ms | 32.4 ms | 33.6 ms |
| 5, taking turns, even speed | 22.5 ms | 19.0 ms | 21.0 ms | |

- In test 4 the phone slowed to about two thirds during the second run, before WebGPU had its turn. So its averages, and the costs of its steps, compare a fast phone with a slow one. Within the slow part WebGPU was 4% behind WebGL; in test 2 it was 10% behind.
- The engine sends the same shaders and passes either way, so what differs is below it: the browser's WebGPU layer and the driver behind it. In test 2 nearly all of the gap was in "rest", not in clouds, trees or ground.
- Test 5 lets the versions take turns within a fraction of a second, and tells drawing apart from waiting. It is the one to go by: the engine beats the page by 15% on WebGL and by 7% on WebGPU. WebGPU is 10% behind WebGL, nearly all of it in "rest" again.

## Next
- **Islands without trees and boats, now and then.** The Mac program's `check archipelago` drew `archipelago-quality-2.png` with them in two of four runs of c975cc8, and without in the other two, with nothing said about an error. The cause is not known; four copies in two at a time may have to do with it, for eight runs of the case by itself were all well.
- The shared app passes its checklist in emulators with Android 14 and 17 (`WALLPAPER-APP-TEST.md`). Look again when that app changes.

## Choices made
- `core/glsl` is the source of the shaders since the new page. The first page keeps its own copy, which stays as it was that day. Its private copy on claude.ai is a version older, before the work on speed; they look the same.
- The Android app stays targeted at Android 16 and run on 11 and up. A higher target changes nothing in what can be drawn: that comes from the graphics driver. Android 17 brings nothing new for wallpapers.

## Tried and dropped
- Half precision for the heaviest shaders (clouds, ground, blending, brush filter). On the phone it was 4% slower than full precision in runs right beside each other, and a little further from the page's picture (0.69 against 0.41 of 255 on average). Most likely the texture reads take the time, not the sums. It is in the history up to 54986c0.
- Preparing the shader programs side by side on several threads: no faster (14.6 s against 15.2 s on a software renderer), and it would have put threads into the engine.
- Drawing ground and trees in one pass, which would save a phone some memory traffic: the trees read the shade the ground pass has just written.

## Held off, with reasons
- **Two things Android 16 offers**, for later: wallpapers that carry their own description (own settings for home and lock screen), and a reading of how much room the graphics chip has left, to lower the detail before the phone gets warm.
- **Refreshing the weather map every 16th frame instead of every 4th** when there are no squalls. Saves well under 1% of a frame, and adds a second rhythm to keep right.
- **Browser code in the engine** (waiting, and filling in smaller texture copies on WebGL). Moving it to `web/` needs a hook of its own for about 30 lines.
- **Graphics device lost while a scene loads.** wgpu ends the process in that case. Catching it means unwinding through wgpu, for a moment of a second or two after the start.
