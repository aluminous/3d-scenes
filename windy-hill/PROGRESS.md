# Port to Rust and WebGPU

The page in `parts/` stays as the reference. The port is a Rust core on wgpu (`core/`) without any browser code, with thin shells around it: `native/` (pictures and timing without a window), a web page and an Android live wallpaper (through `../wallpaper-app/INTERFACE.md`).

## Done

- Original looked through for bugs; one found and fixed: the leaves of a cluster were sorted with a random comparison, so their order depended on the browser.
- The world (land, rocks, places, plants, flight, colors) in Rust. 117 sets of numbers compared with the page's: the same but for rounding.
- All shaders in WGSL, and the renderer.
- Same picture as the page with the same software driver (`tools/compare/compare.sh`). All nine places at 960 × 540: mean difference 0.01 to 0.14 of 255, at most 0.2 % of the pixels more than 8 apart. 25 other pictures (hours, layers, upright, zoomed, storm and calm, on the way, on foot, flying, touch, no smoothing): 0.00 to 0.12.
- As fast as the page with the same software driver. Stone path, 960 × 540, one frame: 12.5 s (page 11.7 s) with Chromium's SwiftShader, 2.7 s (page 5.0 s) with lavapipe.
- Web page (`web/`), 254 KB of compressed WebAssembly.
- The three wallpaper calls (`core/src/wallpaper.rs`) with home screen position, tilt and touch as optional extras, `wallpaper/scene.json` and `thumb.webp`. `wallpaper check` in `native/` runs odd sizes, hours and settings.

## Next

1. Findings of the code review.
2. What WebGPU offers: grass, flowers and paving worked out once by compute shaders and drawn indirectly; smaller rocks in memory.

## Choices made

- WebGPU only. Browsers without it can still open the original page.
- Rocks are carved by a compute shader when the scene loads, not stored.
- Pictures are kept with the bottom row first, as in WebGL, until the last pass. That keeps the shaders comparable with the original's.
- The wind's sound belongs to the web page, not to the core.
- The wallpaper turns the view a little at some places when the screen is upright, because they were framed for a wide page. The web page shows them as the original does.
- Dawn has the light of dusk: the original knows only noon to night.
