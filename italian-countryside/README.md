# Strada bianca

Italian countryside on a bright day in June, drawn live: a white gravel path for bicycles comes from a farmed plain, passes an old oak, poppies and wheat, climbs a green hill, crosses rough pastures, and follows a brook through a wood to the head of a mountain valley, where a wide waterfall comes down. There are eleven places to see it from, and one can walk, fly, or ride the whole path by bicycle. The hours run from early morning to evening. Whoever looks down on the way sees the bicycle. The sky is clear, or has thin clouds of ice in it if one wants them, and nobody else is there.

A core in Rust draws it with WebGPU (wgpu). The land, everything that grows, the farms, the rock wall and the water are worked out while it loads; stones, bark, leaves and petals have their surfaces from free scans (22 MB in `assets/`, all CC0, see `assets/CREDITS.txt`). Thin shells carry the core: a web page, the wallpaper app (`../wallpaper-app/`), and a program that takes pictures without a window.

How far it is, what it costs and what is held back: `PROGRESS.md`.

## Build

Rust 1.97, and for the web page the target `wasm32-unknown-unknown`, `wasm-bindgen` 0.2.130 and `wasm-opt`.

- `web/build.sh OUT` makes the web page: static files, to be served over http.
- `cargo run --profile quick -p native -- "OUT.png:view=1,hour=9,frames=12"` takes a picture. Water and fine grass need some ten frames to settle. `native/src/main.rs` lists all keys; `--time` measures each pass, `--count` says what the triangles are spent on, `--scale 0.5` draws as coarsely as the page does where the frame rate drops, and `--map OUT.png` draws the land from above.
- `COUNTRY_SHADERS=core/src/shaders` lets that program read the shaders from disk, so a change to one needs no build.
- `cargo test -p italian-countryside -p italian-countryside-app` checks what is easily broken unseen: the numbers that Rust and the shaders share, the track (no steep pieces, none in the fields, the farm's drive meets it), a ride to both ends and back, the edge of the waterfall, the places, and what may be left out of a shadow map.
- `tools/` made the files in `assets/`: `fetch.py` downloads the scans, `pack.py` and `rocks.mjs` pack them. After a change to `assets/`, `pack.py app` makes the smaller ones for the wallpaper app. Nobody needs it to build the scene.

## Controls

The same on the page as in every scene; `../controls/` says what hands do.

- W A S D, up and down arrows, or a push in the lower left: walk. Shift hurries.
- Drag, or left and right arrows: look. Wheel or two fingers: come closer.
- E and Q: up and down. E takes off anywhere, Q lands.
- 1 to 9 and 0: the places, 0 is the waterfall.
- T: on the bicycle and off it. It rides to the waterfall by itself, Shift goes faster, and walking gets one off; the bicycle stays there on its stand.
- Space: everything stands still. H: hide the controls. M: sound. F: full screen.

## What is where

`core/` has no browser code, no window and no clock of its own.

- The land: `land.rs` its shape, the track, the fields and what grows where; `cliff.rs` the rock wall, with the edge over which the water comes; `ground.rs` draws the ground.
- What grows: `meadow.rs` sows grass, wheat and flowers round the visitor, `plants.rs` has their shapes, `woods.rs` plants the trees that `trees.rs` grows, `afar.rs` paints the pictures that stand for their twigs, their boughs and at last the whole tree the farther off they are.
- What stands there: `props.rs` the farm and other houses, fences, poles with wires, bales, a sign and a bench; `bike.rs` the bicycle, the one that is ridden and the one at the fence; `rocks.rs` scanned rocks.
- Water: `falls.rs` the waterfall, its mist and the rainbow; `water.rs` the river above it, the pool and the stream.
- How it is drawn: `engine.rs` one frame from start to end, and the detail levels; `stage.rs` everything that comes in many copies; `sight.rs` leaves out what cannot be seen; `shadows.rs`, `sky.rs`, `post.rs` the passes on the finished picture; `gfx.rs` helpers over wgpu.
- Who looks: `visitor.rs` the places, walking, flying, riding and gliding; `camera.rs`; `steer.rs` turns what hands do into what the visitor does.
- `shaders/` pieces in WGSL, joined where they are used. Each says at its top what it is for.

`web/` is the page: `lib.rs` its half in Rust, `page.js` the other, `sound.js` wind, water, birds, crickets and tyres, all made there from noise and a few tones. `app/` has the calls that the wallpaper app makes, and the pictures of `assets/` half as large (5 MB). `wallpaper/scene.json` says which controls there are, on the page and in the app. For tests, `window.__OPT = {manual: true}` before the page's script lets it stand still and hands over `window.__country`.

## Good to know

- One unit is a metre, y points up, north is -z. The track is 1.6 km long and leads from the plain in the south to the pool in the north.
- Everything grows from fixed seeds, so the land is the same on every visit.
- Some rules exist twice, in Rust and in WGSL, and must give the same answer, or grass grows on the track: the way of the track and of the farm's drive, and how far it is to them (`land.rs` and `land.wgsl`, a test compares the numbers); the curve on which the water falls (`water.rs` and `fall_lib.wgsl`).
- How finely something is drawn follows from one measure, how large it looks. A shadow map gets things as the picture shows them where a pixel is as large as one of the map's (`Shadows::coarse`).
- The bicycle that is ridden has five parts that move, each with a matrix for this frame and one for the last. It is drawn to be looked at from the saddle.
- The clouds are drawn into the sky behind everything (`cirrus` in `sky_lib.wgsl`), for each pixel, so they cost nothing where none are wanted. They throw no shadows. What mirrors the sky sees them too.
- Four of the five shadow maps follow the eye and take turns, so the cost of a frame shows only over four of them.
- Blades of grass are lit as if they leaned upwards, so that a meadow looks even. They must hardly shine then, or all of them would mirror the sun at once and turn white.
- There are 16 sorts of trees and bushes with 16 pictures each, which makes 256 layers, all that WebGPU promises. One more sort needs fewer pictures of each (`PICTURES` in `trees.rs`).
- Grass is thinner where the detail is lower, with wider blades and greener ground below. What is seen farther off takes the color of the ground, which knows the same fields.
- Browsers check WGSL more strictly than wgpu does. After a change to a shader, open the page once: all programs are made while loading, so one look finds every mistake.
- It keeps to WebGPU's default limits and asks for no extra features.
- While loading, every picture is handed to the graphics card and waited for before the next, or drivers such as Metal keep all of them twice for a while.
- Nothing here has run on a real graphics card yet, only on software drivers.
