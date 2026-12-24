# Port to Rust and WebGPU

The page in `src/` stays as the reference. The Rust version lives beside it: `gen/` builds the places, their streets, traffic and people (no graphics in it), `core/` draws them with wgpu and has no browser code, and thin shells around it serve the web page (`web/`), a tool that takes pictures (`native/`), and the Android wallpaper (`core/src/wallpaper.rs`).

## Done

- The generator: all six places, roads, traffic, people, street furniture. `tools/numbers.mjs` runs the original and the port side by side, stage by stage, and shows the first number that differs.
- The renderer: materials, clouds, both looks, shadows, water, lens. The first picture of the river city differs from the original by 0.2 of 255 on average.

## In progress

- Match the picture in all places, views, looks and lights: `tools/pictures.mjs` takes the original's pictures, `native` the port's, `compare` measures the difference.
- Web page around the core, with the original as the fallback where there is no WebGPU.
- Wallpaper calls with home screen position and tilt as optional inputs, `wallpaper/scene.json`, thumbnail.

## Next

- Match the speed, with the same software driver on both sides.
- Code review, then use what WebGPU offers: culling in compute shaders, indirect draws.

## Choices made

- The generator computes in 64-bit floats and draws its random numbers in the same order as the page, so both can be compared number by number and a link to a place and a number shows the same city in both.

## Blocked

Nothing.
