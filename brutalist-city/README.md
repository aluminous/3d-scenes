# Endless brutalist city

An endless avenue through a city of brutalist concrete, green and full of life: towers, pods and bridges, halls under skylights, gardens, canals, traffic and people. Fly along it or stroll on the pavement, at any hour and in seven kinds of weather.

It loads no pictures or models: everything is worked out by the program itself, in Rust and WebGPU. The same core draws the web page and the live wallpaper.

`PROGRESS.md` says where it stands, what was measured and what was left out.

## Build and run

```sh
web/build.sh OUT              # the page as static files, to be served over HTTP
cargo test                    # quick checks of the core
cargo run --profile quick -p native -- shots tools/shots.txt out/new      # pictures without a window
cargo run --profile quick -p native -- shots tools/shots.txt out/ray rays # the same with rays, see below
cargo run --profile quick -p native -- shots tools/shots.txt out/baked rays=baked # or with light that rays find only once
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
  - `scene.rs` the camera and the clock, `reins.rs` what a hand does with the camera, `resolution.rs` how many pixels are drawn, `wallpaper.rs` the four calls that `wallpaper-app/INTERFACE.md` asks for.
- `web/` a thin layer between the core and the page: `main.js` the controls, `sound.js` the sound, made up as it plays, `worker.js` builds stretches of the city out of the way.
- `native/` a program without a window, for pictures and times.
- `wallpaper/` what the wallpaper app shows in its list.
- `tools/` comparing pictures, see below.

### Controls

They are the same on the page, in the Android app and in the Mac window: `../controls` works out what hands do, and `Scene::obey` is the one place that acts on it. The camera keeps to its route, as that threads bridges and halls.

| | |
| --- | --- |
| drag, left and right arrows, right stick | look around. The view goes back after a few seconds |
| W and S, up and down arrows, left stick, left thumb | faster and slower, down to a stop. The pace stays where it is let go |
| A and D | a step aside, 1.2 m at most, on foot less |
| Shift | twice as fast while it is held |
| wheel, two fingers | the lens, from 0.7 to 2.5 times as close. It is back to normal after a change of place |

Only on the page: Space stops and goes on, 1 to 8 are the places, H hides the controls, M is for sound and F for the full screen. "Performance" has detail, resolution and frames a second; the page keeps them for the next visit. What else there is on the screen stands in `wallpaper/scene.json`, see `../controls/README.md`. "Auto" is the detail that suits the device, and only the resolution follows how fast it is.

### How a frame is drawn

Numbers that both Rust and shaders need, such as materials and the sizes of lists, are written once, in Rust. `render/numbers.rs` lists them, and every shader gets all of them.

Everything is drawn relative to the camera, so numbers stay small however far one goes. Rows of pictures start at the bottom.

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

### Baked light

`Traced::BAKED` is for those who want most of that look for about the price of a frame without rays. It has a switch of its own in the wallpaper app. It takes the place of the four above: no ray goes out for a pixel. Buildings stand still, so rays look only once for how much light from all sides reaches each of their faces, and the lighting looks it up (`baked.rs`).

- Every face outdoors has a tile in a large picture, with a texel in each corner at least and otherwise about one per meter. It holds the light of the sky, straight or thrown back by others, what sunny places throw back, and what lit windows shed.
- A few tiles are filled in every frame (`Quality::baked` texels), the nearest stretch first, as far as 330 m away. What is not there yet is guessed, and the found light fades in. What a round of rays has found is smoothed within each face before it counts (`settle.wgsl`), and three more rounds follow when nothing else is due.
- All of it is relative to how bright sky and sun are, so clouds and dusk need no new look. Rays go out again only when the sun has moved by 2 degrees, which is about eight minutes, or when clearly more or fewer windows are lit.
- Sun and moon still throw their shadows through the shadow maps, which are sharper than one texel per meter. People, cars, trees and grass are lit as without rays, and so are rooms.

### GSR 2

Qualcomm's Snapdragon Game Super Resolution 2, which is made for the graphics chips of phones, can put the frames together in step 6: `Quality::gsr2`. `gsr2.wgsl` is written after its version of two fragment shaders and says at the top what is different here. It needs no feature of the device. Each pixel costs it a little less than `steady.wgsl`, and the picture comes out a little softer; `PROGRESS.md` has the numbers.

It has a license of its own, `core/src/shaders/gsr2-license.txt`, which has to come along with every program that contains it.

On a Mac, Apple's MetalFX can do the same: `Quality::metalfx`, by way of `../metalfx`. It is slower than both others there. Where the picture is made for `Rgba16Float`, lamps and the sun go beyond white (`metalfx::brighter`).

## Comparing pictures

After a change, take the pictures of `tools/shots.txt` once more and compare them with those from before: `native shots` (above) or, of the page, `node tools/shots.mjs OUT tools/shots.txt out/page`. Then `python3 tools/compare.py out/before out/after sheet.png` says how much they differ.

## The original

The city began as a page in JavaScript and WebGL 2. The port was compared with it number by number, and it stood in for browsers without WebGPU until December 2026. Now it is only in the history, along with the tools for that: `git show 58ba7ed:brutalist-city/js/city.js`, for one. `core/src/assets/lettering.bin`, the letters on shops and buses, was made there from the fonts of a browser, by `tools/lettering.mjs`.

Everything that decides what the city looks like uses 64-bit floats and draws random numbers in a fixed order. One draw more or less changes what comes after it.

## Good to know

- It is always the same city: what is built depends only on the distance along the avenue. Traffic and people near the camera are a small simulation, kept up only around the view.
- Meters, y up, z forward along the avenue, x to the left.
- Noise on surfaces lives in world space and repeats after 3072 m. Every cell size has to divide that, or a seam shows.
- Every kind of weather in `env.rs` has to give every number.
- For checks: with `globalThis.__test = { on: true }` set before the page loads, nothing moves by itself. `__city.city` is the scene. `pose(line)` puts it where a line of `tools/shots.txt` says, `frame(seconds)` draws, `settled()` waits until that is done.

It was checked on Linux with software drawing, in Chromium and without a browser. The core has since run on a graphics card, too, an Apple M5, without a browser. The page has not been gone through on one.
