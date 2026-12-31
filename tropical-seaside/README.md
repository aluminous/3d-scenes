# Castaway cove

A tropical cove drawn live in the browser with Rust and wgpu: a canvas tent under gnarled trees, palms and
undergrowth, driftwood, a moored dinghy, and surf rolling in under cumulus clouds. Everything is generated when
the page starts; there are no textures or models to download.

<img src="crates/cove-web/web/poster.jpg" width="640" alt="A canvas tent on a sandy beach, framed by leaning trees, with driftwood, turquoise surf, islands and cumulus clouds behind it">

## Build and run

```
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130   # the version in Cargo.lock

./build-web.sh            # optimised, into dist/
./build-web.sh --quick    # less optimised but quicker to rebuild, for working on it
python3 -m http.server -d dist 8080
```

Then open <http://localhost:8080> in a browser with WebGPU. Pictures without a browser come from the capture tool:

```
cargo run --profile shot -p cove-shot -- --size 1600x1000 --quality high "beach.png:view=0,hour=17.6,warm=4,frames=24"
```

With `--time` it also lists how long each pass and each step of the start took. Run it with nothing else going on.

## What is where

| Path | What it holds |
|---|---|
| `crates/cove` | The scene and its renderer. Knows nothing about the web, so other shells can use it. |
| `crates/cove-web` | A thin WebAssembly shell, and the page around it in `web/`. The controls come from `wallpaper/scene.json` and `../controls/web`. |
| `wallpaper/` | What the wallpaper app wants to know: the controls, which the page shares, and a picture for its list. The calls that the app makes are in `crates/cove/src/wallpaper.rs`. |
| `crates/cove-shot` | Draws single pictures from the command line. |

In `crates/cove/src`, each Rust file has shaders of a similar name in `shaders/`:

| Files | Subject |
|---|---|
| `water.rs`, `swe.wgsl`, `surf.wgsl`, `sea.rs`, `fft.wgsl`, `caustics.wgsl`, `water.wgsl` | Shallow-water simulation of the surf, wind waves by FFT, foam, caustics, and how the water looks |
| `floats.rs`, `floats.wgsl`, `spray*.wgsl`, `drop.wgsl` | Boat, coconuts and log floating on the simulated water; spray |
| `sky.rs`, `atmosphere*.wgsl`, `clouds.wgsl` | Scattering in the air, clouds, and the light they give |
| `flora.rs`, `leaves.rs` | Trees grown by space colonisation, palms, shrubs, ferns, grass; pictures of leaves for plants further off |
| `props.rs`, `mesh.rs` | Tent, driftwood, dinghy and what lies around the camp; the tools that build shapes |
| `scene.rs` | Where everything stands |
| `world.rs`, `world.wgsl`, `mesh.wgsl` | Choosing what to draw and in how much detail, shadow maps, surfaces of all solid things |
| `terrain.rs`, `terrain.wgsl`, `sand.wgsl`, `materials.rs`, `detail.wgsl` | Beach, rocks, ripples, footprints, wet sand; textures for sand, rock, bark and cloth |
| `lighting.wgsl`, `light.wgsl`, `ssao.wgsl`, `shafts.wgsl` | Sun with soft shadows, sky light, light through leaves, shafts of light |
| `post.rs`, `taa.wgsl`, `bloom.wgsl`, `expose.wgsl`, `final.wgsl` | Building one sharp picture from several frames, glow, exposure, film curve |
| `engine.rs`, `visitor.rs`, `camera.rs` | One frame from start to end, the quality settings; walking, looking and touching |

Two environment variables help while working on shaders: `COVE_SHADERS=crates/cove/src/shaders` reads them from disk
instead of from the binary, and `COVE_DUMP=some/folder` writes out each one as it is handed to the graphics card.

## Controls

Drag to look, W A S D or the up and down arrows to walk (on a phone, push in the lower left), left and right arrows to turn, E and Q to fly up and down,
Shift to hurry, wheel or pinch to zoom. Flying ends where Q reaches the ground. Click the water, the sand or the camp
fire. Space lets the day run or stops it, T switches between looking and touching, 1 to 6 go to the views, H hides the
controls, F is full screen, M is sound.

## Good to know

- As a wallpaper it shows one of the six views, or goes from one to the next every 40 seconds. Changing home screens and
  tilting the phone turn the head, and a finger draws through water and sand. A change of quality takes a new `Engine`.
- The clock starts over after 65 minutes (`LAP`), when nobody looks, or after 4 hours and 20 minutes if somebody always does.
  Swell, waves and foam repeat exactly after that time, so anything new that follows the clock should do so as well, or it
  jumps then, as gulls and falling leaves do.
- Units are metres. y points up with the waterline at 0, and the open sea lies towards -z.
- Everything grows from fixed seeds, so the cove is the same on every visit. Each kind of thing has its own `Rng`, which
  is drawn from in a fixed order: one call more or less changes all that this generator places afterwards.
- A shell gives `Engine::new` a device, a queue, the output format, a size and a `Quality`. For each frame it calls `act`
  with what the visitor did, then `render`. Hour, wind, swell and clouds are in `engine.settings`; call `settle` after a
  big jump in the hour or the clouds. `crates/cove-shot` is the shortest example.
- It asks for WebGPU's default limits and no extra features. The water pass already uses all 16 textures that a shader
  stage may sample by default, so anything new there has to share one.
- Shaders have to pass both naga and Tint, the compiler in Chrome. Tint refuses derivatives inside branches, so use
  `textureSampleGrad` or `textureSampleLevel` there. What phone drivers get wrong: `../wallpaper-app/SCENES.md`.
- `crates/cove-web/web/poster.jpg`, the picture behind the loading bar, is a render of the first view. Make it again when
  that view changes: `cargo run --profile shot -p cove-shot -- --size 1600x1000 --quality medium
  "poster.png:view=0,warm=2.4,frames=30"`, then save it as a progressive JPEG of quality 80.
- The page also runs as an artifact on claude.ai. The `<claude-...>` tags in `index.html` and `globalThis.claude` in
  `page.js` are for that; on any other server they do nothing.
- The build runs `wasm-opt` if it is there, as for the other scenes (`../shared/web/wasm.sh`), which makes the engine 6 % smaller.
  Version 108, the one that apt installs, broke the module; it now stops at the options it is given, so that cannot go unseen.
- `cargo test -p cove` needs no graphics driver. `cargo run --profile shot -p cove --example map -- map.ppm` draws the
  terrain from above.
- So far it has only run with software rendering, in Chromium and on Linux: not on a graphics card, not in Safari or
  Firefox, and not on a phone. The page lowers its resolution by itself when frames take too long.
