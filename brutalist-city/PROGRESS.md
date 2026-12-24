# Port to Rust and WebGPU: where it stands

The original page (`index.html`, `js/`) is kept as the reference. Flaws found in it on the way are fixed in both versions.

| Step | State |
| --- | --- |
| Bugs of the original | looked for before and during the port, about 80 fixed, see below |
| Port: city, halls, things, vehicles, people, traffic, weather, renderer | done |
| Numbers compared with the original (`tools/numbers.mjs`) | all the same, about 65 million values in seven sets |
| Picture compared with the original (`tools/shots.txt`) | matched: 16 views differ by 0.3 to 1.1 of 255 on average. Since then it goes its own way on purpose, see "Beyond the original" |
| Speed compared with the original | matched, then faster: see "Speed" |
| Review of the Rust code by fresh eyes | done: renderer and shells, city and halls, people and traffic, shaders |
| What WebGPU does better | done: see "Beyond the original" |
| Wallpaper: home screen position, tilt, quality, `scene.json` | done, and in the wallpaper app |

## Beyond the original

- Fewer pixels are drawn than shown, each frame in other spots, and the frames before fill the rest. At 44 % of the pixels it comes closer to a perfect picture than all of them did before.
- Compute shaders leave out pieces of the city that others hide: about a third of the triangles is left, without a visible difference.
- Compute shaders sort the street lamps into tiles, so that each pixel looks only at those that reach it.
- Shadows get softer the farther off is what casts them.
- Sunny ground and walls light up the shade around them. A compute shader keeps track of that, a little in every frame.

## Speed

Milliseconds for a frame on software drivers, four processor cores. Nothing has run on a real graphics card or a phone yet.

| | Original | Port |
| --- | --- | --- |
| Chromium's own driver, street, 480 x 270 | 1919 | 893 |
| Chromium's own driver, night, 480 x 270 | 2182 | 1168 |

## Choices

- A core library without any browser code (`core/`), a small program that makes pictures and numbers without a window (`native/`), a web shell (`web/`).
- Everything that decides what the city looks like works in 64-bit floats with the same order of random draws as the original, so that both can be compared number by number, not just by eye.
- Shaders are written by hand in WGSL. Browsers without WebGPU get the original page.
- The sound stays in JavaScript (`js/audio.js`), as it is made with the browser's own audio.
- Nothing beyond `Limits::downlevel_defaults()`, no optional features.

## Fixed in both versions

- Traffic: the lane next to the camera dried up after ten minutes; endless jams at crossings with a bus stop; a bus that drove through people on the stripes; pairs of people who blocked each other for good; people who got off a bus were invisible.
- Vehicles: cars tilted the wrong way on ramps; lamps and grilles sunk into the body; a boat without a stern; windows, floors and roofs of buses and vans with holes.
- People: some flickered every other frame; umbrellas stuck half closed; a dress one could look into; hair that fell apart from afar.
- City: finned facades with dashes of sky from below; about 1,800 pairs of faces that flickered in one another; pools and climbing blocks swallowed by lawns; street lamps on flyovers that pointed away from the road; parapets, stairs and planters without backs; light on one side of the halls that ran the wrong way round; three kinds of garden that could stop the page.
- Shaders: every window in the halls showed a cafe, whatever the sign said; stray black or white pixels in windows; cracks in the road that cut gaps into others; powers of negative numbers, which some phones turn into black spots.
- Page: after a slow spell it never got sharp again.

## Next

- Hide things and people behind buildings as well, and draw them more simply when fewer pixels are drawn.
- Try it on a real phone and a real graphics card.

## Blocked

Nothing.
