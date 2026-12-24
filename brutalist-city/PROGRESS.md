# Port to Rust and WebGPU: where it stands

The original page (`index.html`, `js/`) is kept as the reference. Flaws found in it on the way are fixed in both versions.

| Step | State |
| --- | --- |
| Bugs of the original | about 45 found and fixed, see below |
| Port: city, halls, things, vehicles, people, traffic, weather, renderer | done, draws everything |
| Numbers compared with the original | all the same: 182 million, in seven sets (`tools/numbers.mjs`) |
| Picture compared with the original | 16 views differ by 0.3 to 1.1 of 255 on average, brightness by 0.1 at most |
| Web page around the core | works, with the original as the way out where WebGPU is missing |
| Speed compared with the original, same software driver | next |
| Review of the Rust code by a fresh pair of eyes | renderer and shells in work, the rest next |
| What WebGPU can do better: fewer pixels with the same sharpness, lamps in tiles | tried out in a copy, next |
| Wallpaper: home screen position, tilt, `scene.json` | done as far as the core goes, needs a last look and a thumbnail |

## Choices

- A core library without any browser code (`core/`), a small program that makes pictures and numbers without a window (`native/`), a web shell (`web/`).
- Everything that decides what the city looks like works in 64-bit floats with the same order of random draws as the original, so that both can be
  compared number by number, not just by eye.
- Shaders are written by hand in WGSL. Browsers without WebGPU get the original page.
- The sound stays in JavaScript (`js/audio.js`), as it is made with the browser's own audio.

## Fixed in both versions

- Vehicles: cars tilted the wrong way on ramps; lamps and grilles sunk into the body; a boat without a stern; windows, floors and roofs of buses and vans with holes.
- People: some flickered every other frame; umbrellas stuck half closed; a dress one could look into; hair that fell apart from afar.
- City: finned facades with dashes of sky from below; pools and climbing blocks swallowed by lawns; street lamps on flyovers that pointed away from the road;
  parapets, stairs and planters without backs; light on one side of the halls that ran the wrong way round.
- Shaders: every window in the halls showed a cafe, whatever the sign said; stray black or white pixels in windows; powers of negative numbers, which some
  phones turn into black spots.

## Blocked

Nothing.
