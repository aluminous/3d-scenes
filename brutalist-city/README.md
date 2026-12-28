# Endless brutalist city

An endless avenue through a city of brutalist concrete, green and full of life: towers, pods and bridges, halls under skylights, gardens, canals, traffic and people. Fly along it or stroll on the pavement, at any hour and in seven kinds of weather.

There are two versions, and neither loads any pictures or models: everything is worked out by the program itself.

- **Rust and WebGPU** (`core/`, `web/`, `native/`): the one to work on. The same core draws the web page and the live wallpaper.
- **WebGL 2** (`index.html`, `js/`): the original, kept as the reference and as the page for browsers without WebGPU.

`PROGRESS.md` says where the port stands, what was measured and what was left out.

## The Rust version

```sh
web/build.sh OUT              # the page as static files, to be served over HTTP
cargo test                    # quick checks of the core
cargo run --profile quick -p native -- shots tools/shots.txt out/new      # pictures without a window
cargo run --profile quick -p native -- shots tools/shots.txt out/ray rays # the same with rays, see below
cargo run --profile quick -p native -- shots tools/shots.txt out/two gsr2 0.5  # with GSR 2, half as many pixels along each edge
cargo run --profile quick -p native -- time tools/shots.txt passes        # how long each step of a frame takes
cargo run --profile quick -p native -- wallpaper out/wallpaper            # the live wallpaper: pictures, time and memory
```

The page needs the `wasm32-unknown-unknown` target, `wasm-bindgen` 0.2.130 and binaryen's `wasm-opt`. Without a graphics card, `VK_DRIVER_FILES` can name a software driver for Vulkan.

- `core/` everything that is not about browsers or windows. It gets a `wgpu` device and draws into a picture.
  - `path.rs`, `env.rs`, `climate.rs` the plan: what stands where, and sun, moon and weather for every hour.
  - `city/`, `hall/`, `builder.rs` streets, buildings, gardens, canals and halls, in stretches of 64 m (`stretch.rs`).
  - `props/`, `cars/`, `body/`, `kit.rs` models of trees, furniture, vehicles and people. `gait/` how people walk, stand and sit.
  - `life/` the simulation of traffic, buses, cyclists and people on foot near the camera.
  - `render/`, `shaders/` the drawing.
  - `scene.rs` the camera and the clock, `reins.rs` what a hand does with the camera, `resolution.rs` how many pixels are drawn, `wallpaper.rs` the three calls that `wallpaper-app/INTERFACE.md` asks for.
- `web/` a thin layer between the core and the page: `main.js` controls and sound, `worker.js` builds stretches of the city out of the way.
- `native/` a program without a window, for pictures, times and numbers.
- `wallpaper/` what the wallpaper app shows in its list.
- `tools/` comparing the two versions, see below.

### Controls

They are the same on the page, in the Android app and in the Mac window: `../controls` works out what hands do, and `Scene::obey` is the one place that acts on it. The camera keeps to its route, as that threads bridges and halls.

| | |
| --- | --- |
| drag, left and right arrows, right stick | look around. The view goes back after a few seconds |
| W and S, up and down arrows, left stick, left thumb | faster and slower, down to a stop. The pace stays where it is let go |
| A and D | a step aside, 1.2 m at most, on foot less |
| Shift | twice as fast while it is held |
| wheel, two fingers | the lens, from 0.7 to 2.5 times as close. It is back to normal after a change of place |

Only on the page: Space stops and goes on, 1 to 8 are the places, H hides the controls, M is for sound and F for the full screen. "Picture" has detail, resolution and frames a second; the page keeps them for the next visit. "Auto" is the detail that suits the device, and only the resolution follows how fast it is. The original page has the controls it always had.

### How a frame is drawn

Everything is drawn relative to the camera, so numbers stay small however far one goes. Rows of pictures start at the bottom, as in the original.

1. Four shadow maps and a map of heights. The large ones are drawn less often and carried along, and by moonlight all of them (`shadows.rs`). Along with the heights come two maps of the ground: where the blossoms lie below the trees (`petals.rs`) and where lawns are (`grass.rs`).
2. Compute shaders find pieces of the city that others hide, and list the rest (`hidden.rs`). One of the first frames is looked at closely, to see whether the graphics driver gets the lists right and draws from them (`proof.rs`). Another one lists the tufts of grass near the camera.
3. Color, surface and distance of what is solid go into four pictures, without light (`solid.rs`, `things.rs`).
4. Compute shaders work out which lamps reach which part of the picture, and how much light sunny ground and walls throw back into the shade (`bounce.rs`).
5. Dark corners, clouds and fog, at half size. Then light and reflections, the fog, the lamps and clear glass, all in one pass (`screen.rs`).
6. Fewer pixels are drawn than are shown. Each frame samples other spots, and the frames before fill the rest (`steady.wgsl`, or `gsr2.wgsl`, see below). When frames come late, the page and the wallpaper draw fewer still, step by step, and more again when there is time.
7. Rain, snow, falling petals and the water of fountains go into a picture of their own. The last pass puts everything together with the glow and the exposure (`print.wgsl`).

Without rays it stays within `Limits::downlevel_defaults()` and needs no optional features. The core has no thread, clock or timer of its own: whoever uses it says how much time has passed, and builds the city one stretch at a time.

### Rays

On a graphics card that can trace rays, four things no longer have to be guessed. `Quality::traced` says which of them are found out that way, and what rays may meet.

| | Guessed | With rays |
| --- | --- | --- |
| `mirrors` | Water, glass and wet ground look for what they reflect in the picture itself. Of what is outside of it or hidden, only the outlines of the houses are known. | They reflect what is there. Where the picture does not show it, it has plain colors. |
| `lamps` | Street lamps and headlights shine through everything. | Whatever stands in their light throws a shadow. |
| `sky` | How much light comes from all sides follows from how high the houses around stand. | Rays go out from one pixel in four and look: at the sky, at sunny walls, at lit windows. What the frames before have found counts, too. |
| `bounce` | What sunny places throw back (step 4) is followed through the map of heights, which knows no space below a bridge. | It is followed through the city itself. |

The device has to be made with `Features::EXPERIMENTAL_RAY_QUERY` and with `limits_for_rays()`. Without that feature everything is drawn as always, by the same shaders. No browser has it. `native` shows what rays do, and so does the wallpaper app, which has a switch for them on Android and on a Mac (`wallpaper-app`).

- `rays.rs` keeps the city a second time, as trees of boxes around its triangles: one for each stretch and each kind of thing, built once, and one above them all, built in every frame. People bend, so those nearby are posed on the graphics card first.
- There are two files of shaders for each of the four, with the same functions in both: one ends in `_guess`, the other in `_traced`.
- A face that a ray has met has one color all over. `color_of` in `rays.rs` and `met.wgsl` repeat what the materials say, so a change of a material belongs there as well.

### GSR 2

Qualcomm's Snapdragon Game Super Resolution 2, which is made for the graphics chips of phones, can put the frames together in step 6: `Quality::gsr2`. `gsr2.wgsl` is written after its version of two fragment shaders and says at the top what is different here. It needs no feature of the device. Each pixel costs it a little less than `steady.wgsl`, and the picture comes out a little softer; `PROGRESS.md` has the numbers.

It has a license of its own, `core/src/shaders/gsr2-license.txt`, which has to come along with every program that contains it.

On a Mac, Apple's MetalFX can do the same: `Quality::metalfx`, by way of `../metalfx`. It is slower than both others there. Where the picture is made for `Rgba16Float`, lamps and the sun go beyond white (`metalfx::brighter`).

## The original

Serve this folder over HTTP, for example with `python3 -m http.server`, and open it. There is no build. It is made of modules, so it does not start when opened straight from the disk. The only thing it loads is a typeface, Archivo from Google Fonts, and it does without if that fails. `package.json` only tells Node that the files in `js/` are modules.

- `index.html` the page: loading, controls and styles. The Rust version uses it, too.
- `js/main.js` the loop, the camera in the air and on foot, the controls and the places.
- The plan: `path.js`, `env.js`. What is built: `city.js`, `hall.js`, `builder.js`, and `worker.js`, which builds away from the main thread.
- What stands about: `props.js`, `cars.js`, `kit.js`. People: `body.js`, `gait.js`, `people.js`. What moves: `life.js`.
- Drawing: `renderer.js` the frame, `shaders.js` sky, light, fog and finishing passes, `materials.js` every surface of the city, `propshade.js` and `folkshade.js` things and people, `bake.js` the textures, painted at the start.
- `audio.js` the sound, made up as it plays. The Rust version uses it, too.

## Comparing the two

Everything that decides what the city looks like uses 64-bit floats and draws random numbers in the same order in both versions, so they can be compared number by number. A fix in one belongs in the other as well.

- `tools/numbers.mjs` compares models, plan, weather, people and the simulation. How to use it is at its top.
- `tools/shots.mjs` takes pictures of the original (or of the port's page) at the places in `tools/shots.txt`, `native shots` takes the same ones of the port, and `tools/compare.py` compares two folders of them.
- `tools/lettering.mjs` makes `core/src/assets/lettering.bin`, the letters on shops and buses, from the fonts of a browser.

## Good to know

- It is always the same city: what is built depends only on the distance along the avenue. Traffic and people near the camera are a small simulation, kept up only around the view.
- Meters, y up, z forward along the avenue, x to the left.
- Noise on surfaces lives in world space and repeats after 3072 m. Every cell size has to divide that, or a seam shows.
- Every kind of weather in `env.rs` and `env.js` has to give every number.
- For checks: with `globalThis.__test = { on: true }` set before the page loads, nothing moves by itself.
  - Original: `__city.st` holds place, hour and speed, and `__city.setWeather('rain', true)` changes the weather at once. `__city.stream(9)` asks for what is missing around the camera and returns 1 once all of it is there. `__city.tick(seconds)` moves on and draws one frame. `__test.free = { cam, fwd, up }` puts the camera anywhere.
  - Port: `__city.city` is the scene. `pose(line)` puts it where a line of `tools/shots.txt` says, `frame(seconds)` draws, `settled()` waits until that is done.

Both versions were checked on Linux with software drawing, in Chromium and without a browser. The core has since run on a graphics card, too, an Apple M5, without a browser. The page has not been gone through on one.
