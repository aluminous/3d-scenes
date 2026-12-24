# Port to Rust and WebGPU

The page in `src/` stays as the reference. The Rust version lives beside it: `gen/` builds the places, their streets, traffic and people (no graphics in it), `core/` draws them with wgpu and has no browser code, and thin shells around it serve the web page (`web/`), a tool that takes pictures (`native/`), and the Android wallpaper (`core/src/wallpaper.rs`).

## Done

- The generator: all six places, roads, traffic, people, street furniture. `tools/numbers.mjs` runs the original and the port side by side, stage by stage, and shows the first number that differs.
- The renderer: materials, clouds, both looks, shadows, water, lens. In 41 pictures of all places, looks and lights at 1280 x 800, the port differs from the original by 0.01 to 0.29 of 255 on average. The largest local difference: the flecks in falling water lie a little differently.
- Speed: with the same software driver, ten views took 38.2 s of work in the original and 35.9 s in the port before any optimization.
- First optimization, 22.2 s for the same ten views: a compute shader picks the trees to draw and how finely (indirect draws), shadows of all that stands still are kept while the view hardly moves, walls that face away are left out, near things are drawn first.
- Review of the renderer by fresh eyes: repairs are in, also in the original where it had the same fault.

## In progress

- Review of the generator, six parts at once. What is clear-cut is fixed in both versions.
- The web page: every button, key and gesture clicked through in a browser.
- Wallpaper calls: written, not yet drawn.

## Next

- Pictures and speed once more after the repairs, against the original with the same repairs.
- A better picture where it costs little.
- `wallpaper/thumb.webp`.

## Choices made

- The generator computes in 64-bit floats and draws its random numbers in the same order as the page, so both can be compared number by number and a link to a place and a number shows the same city in both.
- All houses of a city share one stream of random numbers. A repair that changes how many are drawn would give the tuned cities another face, so such repairs are left out and listed.
- Browsers round `sin`, `cos` and the like differently. For some numbers (canals 3, hills 11, harbour 3) that is enough to give another city than the page shows in a given browser.

## Blocked

Nothing.
