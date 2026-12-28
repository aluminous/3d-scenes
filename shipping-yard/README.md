# Overgrown yard

An abandoned container yard in the tropics, taken over by palms, ivy and bougainvillea. Walk or fly through it at any hour, dry or in the rain.

It is written in Rust on wgpu. In a browser it needs WebGPU; without it the page shows pictures and says why.

- `src/` the scene and its renderer. Only `web.rs` knows about browsers.
  - `scene.rs` where everything stands, and the eight viewpoints
  - `app.rs` what happens there: the visitor, the sun, weather, doors
  - `grow/` plants, built leaf by leaf; `flora.rs` lists the species
  - `hard.rs` containers, props, the crane and the skyline
  - `render/` the renderer, with its shaders in `shaders/`. `mod.rs` runs the frame, `pipes.rs` builds the pipelines, `targets.rs` holds what depends on the window's size, `cull.rs` picks what is drawn and at which detail
  - `web.rs` the scene on a canvas
  - `bin/shot.rs` the scene as a picture, without a window
- `../controls/` what hands, keys and game controllers mean, and how resolution and quality follow from how long frames take: shared with the other scenes
- `../metalfx/` Apple's MetalFX, which can put the frames together on a Mac (`Renderer::use_metalfx`), and what lets lamps and the sun go beyond white on a bright screen
- `web/` the page around it: loading, controls and sound. Its five pictures are renders of the scene, one of them for upright screens, so make them again when the scene changes.
- `wallpaper/` the scene's controls, for the page and the wallpaper app, and its picture in the app's list
- `assets/fonts/` the letters painted on the containers, cut down to what is used, with their licences
- `tools/` checks for the built page
- `PROGRESS.md` what is done, open or left out, and why

The live wallpaper in `../wallpaper-app/scenes/shipping-yard` runs this crate without its default features. `PROGRESS.md` lists the calls it relies on.

## Build

- Web: `./build.sh` makes `dist/`, to be served over HTTP. It needs `rustup target add wasm32-unknown-unknown` and `cargo install wasm-bindgen-cli --version 0.2.130`. With `wasm-opt` from binaryen the program comes out a fifth smaller. `WASM_BINDGEN` and `WASM_OPT` say where they are when they are not on the path.
- A picture: `cargo run --profile fast --bin shot -- view=1 hour=19 size=1280x720 warm=6 out=courtyard.png`. Views count from 0 in the order of the page. `tap=0.3,-0.1` touches that point of the picture first.

## Check

- `cargo test --profile fast --lib`
- On a built page: `node tools/controls.js`, `node tools/fallbacks.js` and `node tools/frames.js 2`. Once, before that: `cd tools && npm install && npx playwright install chromium`.

So far it has only run in Chromium and on Linux, with software drawing: not on a graphics card, not in Safari or Firefox, not on a phone.
