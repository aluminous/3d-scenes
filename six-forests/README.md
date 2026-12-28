# Six forests

A procedurally generated 3D forest for the browser: redwoods, autumn maples, birch and pine, snowy spruce, a cypress swamp and cherry blossom, at any hour of the day and in nine kinds of weather. Written in Rust and drawn with WebGPU.

Where everything stands is decided by code from the seed. The photo scans supply surfaces and a few small models, never placement.

## The crates in `rust/`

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

`?test` in the address loads the forest without starting the animation, and `window.forest` is the scene.

It began as a page in three.js, which the port was compared with. Since December 2026 that page is only in the history: `git show 58ba7ed:six-forests/js/main.js`, for one.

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
