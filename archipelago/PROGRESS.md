# Above the archipelago: progress

## Needs a person
- **The wallpaper on a warm phone.** The app now asks for less when frames come late (`Scene::scale`, below). Whether the steps can be seen, and how well they keep up, only shows on a phone in use.

- **The web page on a phone, with WebGPU** (`web/`). It used WebGL first until 28 December 2026, as that was about 10% faster on the phone (below). Is it still fast enough, and how long does it take to start?

## Done
- The web page has everything the first one, on WebGL 2, had: time, clouds, squalls, length of a day, detail (up and down by itself, as `controls/src/pace.rs` finds that the card keeps up), looking around by finger, mouse and keys, height, pace and course of the flight (new, as in the app), other islands, full screen, hours by name in the address, no lightning and a pause at the start for those who want little motion. Stepped alike in the same browser, the two pages differed by 0.002 of 255 on average. New: it builds the scene again where it was when the browser takes the graphics device away.
- The page's program is below 0.4 MB compressed. With WebGL in it, it was 1.2 MB.
- The scene, its engine and the web version are in this folder. Build output is not. The first Android app was taken out once the shared one did everything it did; it is in the history up to f6d32de.
- The engine fits the shared wallpaper app: the adapter in `wallpaper-app/scenes/archipelago` drives it as it is.
- Code review of the engine and of the first Android app, each by a reviewer who had not seen the code before. No difference in the picture and no lasting leak found. The clear-cut findings are fixed.
- Less work per frame for the same picture:
  - one pass instead of three for sharpening clouds and ground and putting them together
  - a quarter of the shadow map's memory traffic per frame
  - one weather lookup less per step through a cloud
  - lamps drawn with four corners instead of six
  - the brush filter keeps its samples in a few variables instead of arrays
- `Scene::scale`: how sharp the picture is drawn, as a share of what the scene finds best for its detail, or of all the pixels of the window. The wallpaper app decides when: on a slow or hot phone, on battery saver, behind the app drawer, or by hand. With fewer pixels than usual the clouds are also drawn every other frame. The surface keeps its size down to a half; below that, and where the share is one of the window, it shrinks too, as the brush filter would otherwise be much of the work. The scene does not measure its own speed. The web page still steps its detail down by itself, in `main.js`.
- Cloud height: from the sea to the base of the clouds, 0.5 to 3.5 km, 1.25 by itself (`State::raise_clouds`). The viewer rises and sinks with them, so that the scene stays one from above; by hand one can still sink to 1.9 km, and so below high clouds. Lower clouds would lie on the islands, higher ones come near the veils of ice. In software a frame takes as long at both ends as by itself.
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
- `core/glsl` is the source of the shaders. The first page, with a copy of its own, is only in the history.
- WebGPU only. The page could draw through WebGL 2 as well until 28 December 2026. That made its file more than three times as large, and needed code of its own for smaller texture copies.
- The Android app stays targeted at Android 16 and run on 11 and up. A higher target changes nothing in what can be drawn: that comes from the graphics driver. Android 17 brings nothing new for wallpapers.

## Tried and dropped
- Half precision for the heaviest shaders (clouds, ground, blending, brush filter). On the phone it was 4% slower than full precision in runs right beside each other, and a little further from the page's picture (0.69 against 0.41 of 255 on average). Most likely the texture reads take the time, not the sums. It is in the history up to 54986c0.
- Preparing the shader programs side by side on several threads: no faster (14.6 s against 15.2 s on a software renderer), and it would have put threads into the engine.
- Drawing ground and trees in one pass, which would save a phone some memory traffic: the trees read the shade the ground pass has just written.

## Held off, with reasons
- **Two things Android 16 offers**, for later: wallpapers that carry their own description (own settings for home and lock screen), and a reading of how much room the graphics chip has left, to lower the detail before the phone gets warm.
- **Refreshing the weather map every 16th frame instead of every 4th** when there are no squalls. Saves well under 1% of a frame, and adds a second rhythm to keep right.
- **Browser code in the engine** (waiting for the graphics card). Moving it to `web/` needs a hook of its own.
- **Graphics device lost while a scene loads.** wgpu ends the process in that case. Catching it means unwinding through wgpu, for a moment of a second or two after the start.
