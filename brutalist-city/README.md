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
  - `scene.rs` the camera and the clock, `wallpaper.rs` the three calls that `wallpaper-app/INTERFACE.md` asks for.
- `web/` a thin layer between the core and the page: `main.js` controls and sound, `worker.js` builds stretches of the city out of the way.
- `native/` a program without a window, for pictures, times and numbers.
- `wallpaper/` what the wallpaper app shows in its list.
- `tools/` comparing the two versions, see below.

### How a frame is drawn

Everything is drawn relative to the camera, so numbers stay small however far one goes. Rows of pictures start at the bottom, as in the original.

1. Four shadow maps and a map of heights. The large ones are drawn less often and carried along, and by moonlight all of them (`shadows.rs`). Along with the heights come two maps of the ground: where the blossoms lie below the trees (`petals.rs`) and where lawns are (`grass.rs`).
2. Compute shaders find pieces of the city that others hide, and list the rest (`hidden.rs`). One of the first frames is looked at closely, to see whether the graphics driver gets the lists right and draws from them (`proof.rs`). Another one lists the tufts of grass near the camera.
3. Color, surface and distance of what is solid go into four pictures, without light (`solid.rs`, `things.rs`).
4. Compute shaders work out which lamps reach which part of the picture, and how much light sunny ground and walls throw back into the shade (`bounce.rs`).
5. Dark corners, clouds and fog, at half size. Then light and reflections, the fog, the lamps and clear glass, all in one pass (`screen.rs`).
6. Fewer pixels are drawn than are shown. Each frame samples other spots, and the frames before fill the rest (`steady.wgsl`). When frames come late, the page and the wallpaper draw fewer still, step by step, and more again when there is time.
7. Rain, snow, falling petals and the water of fountains go into a picture of their own. The last pass puts everything together with the glow and the exposure (`print.wgsl`).

It stays within `Limits::downlevel_defaults()` and needs no optional features. The core has no thread, clock or timer of its own: whoever uses it says how much time has passed, and builds the city one stretch at a time.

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

So far both versions have been checked only on Linux with software drawing, in Chromium and without a browser, not on a graphics card.
