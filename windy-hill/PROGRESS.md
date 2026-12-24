# Port to Rust and WebGPU

The page in `parts/` stays as the reference. The port is a Rust core on wgpu (`core/`) without any browser code, with thin shells around it: `native/` (pictures and timing without a window), a web page and an Android live wallpaper (through `../wallpaper-app/INTERFACE.md`).

## Done

- Original looked through for bugs; one found and fixed: the leaves of a cluster were sorted with a random comparison, so their order depended on the browser.
- The world (land, rocks, places, plants, flight, colors) in Rust. 117 sets of numbers compared with the page's: the same but for rounding.
- All shaders in WGSL, and the renderer. All nine places come out the same as the page with the same software driver, 960 × 540: mean difference 0.01 to 0.14 of 255, at most 0.2 % of the pixels more than 8 apart.

## Next

1. Speed with the software renderer (now slower than the page: the grass).
2. Review of the Rust code by a fresh reviewer.
3. What WebGPU offers: grass worked out by compute shaders, drawn indirectly.
4. Web page, wallpaper files, tilt, touch and home screen position.

## Choices made

- WebGPU only. Browsers without it can still open the original page.
- Rocks are carved by a compute shader when the scene loads, not stored.
- Pictures are kept with the bottom row first, as in WebGL, until the last pass. That keeps the shaders comparable with the original's.
- The wind's sound belongs to the web page, not to the core.
