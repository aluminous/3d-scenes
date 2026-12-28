# Six forests

A procedurally generated 3D forest for the browser: redwoods, autumn maples, birch and pine, snowy spruce, a cypress swamp and cherry blossom, at any hour of the day and in nine kinds of weather. Written in three.js as plain ES modules, with no build step.

Where everything stands is decided by code from the seed. The photo scans supply surfaces and a few small models, never placement.

`rust/` holds the same forest in Rust and WebGPU, see [below](#the-port-in-rust). This folder is what it was made from.

## Run it

Serve this folder with any static file server:

```
python3 -m http.server 8000
```

three.js 0.170.0 comes from jsDelivr (see the import map in `index.html`) and the typeface from Google Fonts, so it needs a network connection.

For scripts, `?test` loads the forest without starting the animation, and `window.__forest` holds the scene, the camera, the settings (`S`) and `render(dt)`.

## Where things are

| File | What it does |
| --- | --- |
| `js/main.js` | Start-up, weather and quality presets, and the order of passes in a frame |
| `js/world.js` | Terrain, erosion, water, trail, biomes, and where every plant stands |
| `js/species.js` | The 46 tree forms: how each is built, what it wears, where it grows |
| `js/trees.js` | Grows the meshes at three levels of detail; also plants, logs and rocks |
| `js/materials.js` | Shaders for ground, plants, grass, litter and distant trees |
| `js/glsl.js` | Lighting shared by all of those: sun, sky, shadows, clouds, wind |
| `js/sky.js` | Atmosphere, sun and moon, stars, aurora, clouds |
| `js/effects.js` | Rain, snow, blown leaves, fireflies, lightning, birds |
| `js/post.js` | Occlusion, water, volumetric light, depth of field, bloom, exposure |
| `js/camera.js` | The filmed tour, walking and flying |
| `js/textures.js` | Loads the atlases, makes the 3D noise |
| `js/audio.js`, `js/ui.js`, `js/noise.js` | Synthesised sound, controls, seeded random numbers |

## The port in `rust/`

The scene is a library that knows nothing about browsers, so that other programs can show it too. The page is a thin shell around it, and so is the live wallpaper in [wallpaper-app](../wallpaper-app). [rust/PROGRESS.md](rust/PROGRESS.md) tells what is done, what comes next and what was decided on the way.

| Crate | What it does |
| --- | --- |
| `grow` | Grows the land and every plant on it from the seed |
| `forest` | Time, weather, camera, and all drawing (`src/gpu/` and `src/shaders/`) |
| `web` | The page: canvas, controls and sound |
| `wallpaper` | The live wallpaper's calls and settings, with small copies of all assets inside |
| `shot` | Draws single frames without a window, for tests |

To build the page into `rust/dist/` and serve it:

```
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130
cd rust
./build-web.sh         # uses a recent wasm-opt from binaryen if it is there
python3 -m http.server 8000 --directory dist
```

It needs a browser with WebGPU. `cargo test` checks that seeds still grow the same forests and that every shader is valid.

## Assets

`assets/` holds three atlases, each as three pictures of the same grid. Cells are numbered row by row from the top left.

| | Grid | `_c` | `_n` | `_m` |
| --- | --- | --- | --- | --- |
| `bark` | 4 × 4 | colour (sRGB) | normal x, normal y, roughness | height, occlusion |
| `ground` | 3 × 2 | colour (sRGB) | normal x, normal y, roughness | height, occlusion |
| `leaf` | 4 × 6 | colour (sRGB) | normal x, normal y, how much light shines through (half size) | cut-out, what is twig |

`models.json` holds the ferns, rocks, log, stump and boulder. `v` lists 8 whole numbers per vertex: position in millimetres, normal × 127, texture coordinates × 4096. `i` lists the triangles.

All scans are CC0, from Poly Haven and ambientCG; `assets/CREDITS.txt` lists them.

### Rebuilding them

Only needed to change a texture or a model. The scans are a 140 MB download into `tools/work/`, which is not committed.

```
cd tools
pip install -r requirements.txt
npm install && npx playwright install chromium
python3 fetch.py       # downloads the scans
node meshes.mjs        # simplifies the models into models.json
node shoots.mjs        # photographs the shoots of a scanned fir
python3 atlases.py     # packs the atlases
```

`tools/painted/` holds the few layers that were drawn by code rather than scanned.
