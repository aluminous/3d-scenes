# Rolling dunes

A live sea of sand: eight places to see it from, from the great dune on the horizon to single grains a hand's breadth away, at any hour, with as much wind and dust as you like. The dunes were grown by a wind simulation, and the sky is worked out from measured desert dust. No grain is ever a thing of its own, except the few that hop past in the wind.

A core in Rust draws it with WebGPU (wgpu). Thin shells carry the core: a web page, an Android live wallpaper (`../wallpaper-app/`), and a program that takes pictures without a window. There are no photos or models in it. The land, the ripples and the dust are 2.6 MB of numbers that `grow/` makes.

Why it is built this way, and what the physics rest on: `PLAN.md`. What has been checked and what is open: `PROGRESS.md`.

## Build

Rust 1.97, and for the web page the target `wasm32-unknown-unknown`, `wasm-bindgen` 0.2.130 and a recent `wasm-opt` (npm's `binaryen` has it).

- `web/build.sh OUT` makes the web page: static files, to be served over http.
- `cargo run --release -p native -- OUT dusk:place=1,hour=18.2` writes `OUT/dusk.png`. `native/src/main.rs` lists all keys; `frames=10` also measures how long each pass takes. With `at=`, `to=`, `pitch=` and others you can look from anywhere, to find new places.
- `cargo run --release -p grow -- erg OUT` grows the sand sea again and writes it into `core/data/`; also `pan`, `ripples` and `light`. The sand sea takes about nine minutes on four processor cores. Steps that are done are kept in `OUT` and not done again, so empty it after a change to the simulation. It also draws the land from above there.
- `cargo run --release -p native --bin check` makes the calls of the wallpaper app with odd sizes, hours and settings.
- `cargo test -p rolling-dunes` checks the shaders, the light, the marks in the sand, that no sand lies steeper than it can, and the wallpaper's list of places.

## What is where

`grow/` runs only when the land is to change:

- `sim.rs` the wind, what sand it carries, and how sand slides. `rocks.rs` outcrops and hard ground, `ripples.rs`, `dust.rs` how dust scatters light, `main.rs` which land is grown by which winds.

`core/` has no browser code, no window and no clock of its own:

- `places.rs` the eight places. `scene.rs` one frame from start to end.
- `land.rs` heights, slopes, and the sweeps that find shadows and still air. `mesh.rs` the ground as triangles, made once for a place, without what is never seen from there. `marks.rs` furrows and slides.
- `sky.rs` and `air.rs` sun, moon, sky and dust, in twelve wavelengths.
- `wallpaper.rs` the scene as a live wallpaper: the calls of `../wallpaper-app/INTERFACE.md`.
- `shaders/`: `common.wgsl` is put before all others. `air.wgsl` the sky, `ground.wgsl` the sand at every distance, `smoke.wgsl` what blows off the crests, `hops.wgsl` single grains, `glare.wgsl`, `final.wgsl` focus, exposure and the photo look.

`web/` is the page round it, `native/` pictures and timing, `wallpaper/` what the app needs to know about the scene, `study/` the first experiments, in Python.

## Good to know

- The sky is dustier than the sunlight, on purpose. Real dust that thick would take the shadows away; photos show both, and so does this. See `PLAN.md`, section 2.
- What a pixel covers on the ground is worked out in the shader and not asked of the graphics card, which is wrong along the edges of patches. That is what keeps ripples and grains from flickering.
- Noise from a picture has kinks. Bend ripples with it, and rows of dark dots appear. Ripples are bent by sums of sines.
- Browsers check WGSL more strictly than wgpu does: no `a*b ^ c` without brackets, for one. After a change to a shader, open the page once.
- The places stand on crests that are a meter wide. Grow the land differently, and they have to be found again.
