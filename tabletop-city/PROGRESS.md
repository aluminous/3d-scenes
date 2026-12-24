# Port to Rust and WebGPU: progress

The page in `src/` stays as the reference; the Rust version lives beside it. What is where, and how to build it, is in `README.md`.

## Done

- **The generator**: all six places, roads, traffic, people, street furniture. `tools/numbers.mjs` runs the original and the port side by side, stage by stage, and shows the first number that differs.
- **The renderer**: materials, clouds, both looks, shadows, water, lens. Before any optimization, 41 pictures of all places, looks and lights at 1280 x 800 differed from the original by 0.01 to 0.29 of 255 on average. The largest local difference: the flecks in falling water lie a little differently.
- **Speed**: with the same software driver, ten views took 38.2 s of processor time in the original, 35.9 s in the port, and 22.2 s after the first optimization. A compute shader picks the trees to draw and how finely (indirect draws), shadows of all that stands still are kept while the view hardly moves, walls that face away are left out, and near things are drawn first: a pixel is painted 1.4 to 1.8 times on average.
- **The web page**: every button, key and gesture clicked through in a browser. Browsers without WebGPU get the original.
- **The wallpaper calls** (`core/src/wallpaper.rs`): drawn in all places, looks and lights, in portrait. The home screens shift the view, tilting the phone moves the camera a little, and the light follows the time of day. It looks right without either input.
- **Review by fresh eyes**: the renderer, and most of the generator. Repairs are in the original too where it had the same fault.

## In progress

- The last parts of the generator's review.
- Improvements beyond the original: warning lights on masts and towers, headlight beams, lit windows that change now and then, light discs in the blur, a cheaper blur and cheaper slanted textures on phones.

## Next

- Pictures and speed once more, against the original with the same repairs. The improvements come in after that, so that the comparison stays fair.

## Choices made

- The generator computes in 64-bit floats and draws its random numbers in the same order as the page. So both can be compared number by number, and a place and a number give the same city in both.
- All houses of a city share one stream of random numbers. A repair that changes how many are drawn would give the tuned cities another face; such repairs are left out and listed.
- Browsers round `sin`, `cos` and the like differently. For some numbers (canals 3, hills 11, harbour 3) that is enough to give another city than the page shows in a given browser.
- The wallpaper's settings: place, city, look, which view, how strong the miniature effect is. The light is not a setting, since the app passes the time of day.

## Blocked

Nothing.
