# Rolling dunes

A live sea of sand: nine places to start from, from the great dune on the horizon to fallen rocks and to single grains a finger's breadth away, at any hour, with as much wind and dust as you like. From each of them you can fly over the sand and come down to it. The dunes were grown by a wind simulation, and the sky is worked out from measured desert dust. The wind comes in gusts. It drives sand over the ground in streamers and carries it off the crests, and on the slip face sand really breaks loose and runs down: the graphics card works all of that out while you watch. The grains on the ground are one small heap, laid out again and again with other colors and another tilt. Only the few that hop past in the wind are drawn one by one. Their sizes and shapes are those that were measured in dunes. Rocks are broken anew for every spot: layers, joints across them, and the blocks that fell out. Sand piles up in their corners and trails off behind the boulders.

A core in Rust draws it with WebGPU (wgpu). Thin shells carry the core: a web page, an Android live wallpaper (`../wallpaper-app/`), and a program that takes pictures without a window. There are no photos or models in it. The land, the ripples and the dust are 3 MB of numbers that `grow/` makes.

Why it is built this way, and what the physics rest on: `PLAN.md`. What has been checked and what is open: `PROGRESS.md`.

## Moving about

On the web page, and with fingers also on the scene's own page in the wallpaper app:

| | Look around | Move | Come closer |
|---|---|---|---|
| Fingers | drag with one | drag with two | spread two |
| Mouse | drag | drag with the right button, or with Shift | wheel |
| Keys | arrows | W A S D, and Q and E for down and up | |

Two quick taps in the app, or on the web page the button of the place you are at, bring you back to where you stood at first. On the web page keys 1 to 9, or the buttons, go to a place, and H hides the controls.

On a home screen fingers belong to the launcher, so there the wallpaper moves only with the home screens and the tilt of the phone. The furrows that a finger once drew are switched off everywhere, because they did not look like furrows yet; `marks.rs` still has them, and `touch=` in `native` shows one.

## How many pixels it draws

The page draws as sharply as the device can: it begins with fewer pixels than the screen has, tries more while no frame comes late, and takes them back when it gets slow. "Controls" shows how many it draws, and how fast. In the app that is up to the setting "Detail".

"Upscaling: GSR 2", on the page and in the app, draws the land with fewer pixels and makes the picture out of several frames in a row, up to twice as wide and high as the land was drawn. It is off by default. At rest the picture is close to one drawn in full; while the view moves, edges may show small steps. The benchmark in the app can compare it with "Off".

## Build

Rust 1.97, and for the web page the target `wasm32-unknown-unknown`, `wasm-bindgen` 0.2.130 and a recent `wasm-opt` (npm's `binaryen` has it).

- `web/build.sh OUT` makes the web page: static files, to be served over http.
- `cargo run --release -p native -- OUT dusk:place=1,hour=18.2` writes `OUT/dusk.png`. `native/src/main.rs` lists all keys; `frames=10` also measures how long each pass takes, and `upscale=2` tries GSR 2. With `go=` you walk or fly off from a place, as visitors of the page do. With `at=`, `to=`, `pitch=` and others you can look from anywhere, to find new places.
- `cargo run --release -p grow -- erg OUT` grows the sand sea again and writes it into `core/data/`; also `pan`, `ripples` and `light`. The sand sea takes about twelve minutes on four processor cores. Steps that are done are kept in `OUT` and not done again, so empty it after a change to the simulation. It also draws the land from above there.
- `cargo run --release -p native --bin check` makes the calls of the wallpaper app with odd sizes, hours and settings, and goes through a day at every place to see that no picture is black. It also checks that quick fingers are not lost, that the first picture with GSR 2 is right, that sliding sand neither piles up without end nor vanishes, and that as much sand runs over the ground as is drawn. `check odd`, `check days` and `check slides` do a part each.
- `cargo test -p rolling-dunes` checks the shaders, the light, the marks in the sand, that no sand lies steeper than it can, that it piles up in the corners of rocks, that the ground has no gaps and hides nothing that can be seen, the camera, jumps of the clock, and the wallpaper's list of places.

## What is where

`grow/` runs only when the land is to change:

- `sim.rs` the wind, what sand it carries, and how sand slides. `slips.rs` makes the edges of the slip faces smooth lines afterwards, and lays the sand below them as it lies when poured. `rocks.rs` where the outcrops stand for the wind, and the hard ground 30 m below the sand, `bare.rs` lays sand under them again, as `core` draws them, `ripples.rs`, `dust.rs` how dust scatters light, `main.rs` which land is grown by which winds.

`core/` has no browser code, no window and no clock of its own:

- `places.rs` the nine places. `scene.rs` one frame from start to end.
- `land.rs` heights, slopes, and the sweeps that find shadows and still air. `shadows.rs` when to sweep again. `marks.rs` furrows.
- `ground.rs` chooses for every frame which squares of ground are drawn, and how fine each is. `crests.rs` where sand blows off.
- `streamers.rs` sand that runs over the ground. `plume.rs` the air behind a crest, and what it carries off there. `slides.rs` sand that slides down a slip face.
- `rocks.rs` breaks a rock into its blocks, for an eye that is near or far. `drifts.rs` piles sand up beside it. `outcrops.rs` picks the triangles that can be seen, and draws them and what they keep of the sun and the sky.
- `camera.rs` drags, pinches and keys. `lens.rs` what the eye sees from where it stands.
- `sky.rs`, `air.rs` and `moon.rs` sun, moon, sky and dust, in twelve wavelengths. `tile.rs` pours the small heap of grains.
- `upscale.rs` GSR 2: a large picture out of several small ones.
- `wallpaper.rs` the scene as a live wallpaper: the calls of `../wallpaper-app/INTERFACE.md`.
- `shaders/`: `grain.wgsl` (the faces of a grain, and what it is made of) and `common.wgsl` are put before most others. `air.wgsl` the sky, `ground.wgsl` the sand at every distance, `tile.wgsl` the heap, `rock.wgsl` rock and how it chips, `beside.wgsl` its shadow, and the sand piled up beside it, `streamers.wgsl` sand that runs over the ground, `running.wgsl` how the piece it does that on is laid over all of the land, `plume.wgsl` and `slice.wgsl` the air behind a crest, `smoke.wgsl` what it carries as one sees it, `slides.wgsl` sliding sand, `hops.wgsl` grains that fly, `upscale.wgsl` GSR 2, `blur.wgsl` what is out of focus, `glare.wgsl`, `final.wgsl` exposure and the photo look.

`web/` is the page round it, `native/` pictures and timing, `wallpaper/` what the app needs to know about the scene, `study/` the first experiments, in Python.

## Good to know

- The sky is dustier than the sunlight, on purpose. Real dust that thick would take the shadows away; photos show both, and so does this. See `PLAN.md`, section 2.
- What a pixel covers on the ground is worked out in the shader and not asked of the graphics card, which is wrong along the edges of patches. That is what keeps ripples and grains from flickering.
- A flash that is smaller than a pixel blinks with every move, and out of focus it blinks as a whole disc. So a face in the heap flashes only where the picture of the heap does not mix it with its neighbor, and from where faces are too small or too blurred, `glitter` scatters glints that are a pixel wide and lie still on the ground.
- Noise from a picture has kinks. Bend ripples with it, and rows of dark dots appear. Ripples are bent by sums of sines.
- Browsers check WGSL more strictly than wgpu does: no `a*b ^ c` without brackets, for one. After a change to a shader, open the page once.
- The places stand on crests that are a meter wide. Grow the land differently, and they have to be found again.
- The ground is worked out relative to the eye. More than 2 km from the corner of the land, 32-bit numbers go in steps of 0.24 mm, and that is the size of a grain.
- The wind has a clock of its own (`Scene::clock`), which runs faster in a strong wind. Whatever repeats with it has to come round after 8192 of its seconds, or the picture jumps then. Sand slides by real time.
- What the wind carries and what slides goes on only while somebody looks. `core/data/slides.bin` is how a slip face looks after a minute of slides, so that it is not smooth when one arrives. After a change to `slides.rs`, `native` makes it anew with `slid=`.

## Whose work is in it

`core/src/shaders/upscale.wgsl` is Snapdragon Game Super Resolution 2, rewritten in WGSL and changed for this scene. Copyright (c) 2023-2024, Qualcomm Innovation Center, Inc., under the BSD 3-clause license. Its full text, which has to stay with the code, stands at the head of that file.
