# Port to Rust and WebGPU

The page in `src/` stays as the reference. The Rust version lives beside it: `gen/` builds the places, their streets, traffic and people (no graphics in it), `core/` will draw them with wgpu, thin shells around it will serve the web page, a tool for pictures, and the Android wallpaper.

## Done

- Shared base of the generator: maths, random numbers, polygons, curves, the geometry builder, shorelines, street grids.
- `tools/numbers.mjs` runs the original and the port side by side, stage by stage, and shows the first number that differs. The base agrees.

## In progress

- City builders of the six places, roads and traffic, people, street furniture (`gen/`).
- Renderer (`core/`).

## Next

- Match the picture, then the speed, with the same software driver on both sides.
- Web page around the core, with the original as the fallback where there is no WebGPU.
- Code review, then use what WebGPU offers: culling in compute shaders, indirect draws.
- Wallpaper calls with home screen position and tilt as optional inputs, `wallpaper/scene.json`, thumbnail.

## Choices made

- The generator computes in 64-bit floats and draws its random numbers in the same order as the page, so both can be compared number by number and a link to a place and a number shows the same city in both.

## Blocked

Nothing.
