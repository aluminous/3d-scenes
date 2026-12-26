# Port to Rust and WebGPU: where it stands

The original page (`index.html`, `js/`) is kept as the reference. Flaws found in it on the way are fixed in both versions.

| Step | State |
| --- | --- |
| Bugs of the original | looked for before and during the port, about 95 fixed, see below |
| Port: city, halls, things, vehicles, people, traffic, weather, renderer | done |
| Numbers compared with the original (`tools/numbers.mjs`) | all the same, about 65 million values in seven sets |
| Picture compared with the original (`tools/shots.txt`) | matched: 16 views differ by 0.3 to 1.1 of 255 on average. Since then it goes its own way on purpose, see "Beyond the original" |
| Speed compared with the original | matched, then faster: see "Speed" |
| Review of the Rust code by fresh eyes | done: renderer and shells, city and halls, people and traffic, shaders, and once more everything that came after |
| What WebGPU does better | done: see "Beyond the original" |
| Wallpaper: home screen position, tilt, quality, fewer pixels on a slow or hot phone, `scene.json` | done, and in the wallpaper app |

## Beyond the original

- Fewer pixels are drawn than shown, each frame in other spots, and the frames before fill the rest. At 44 % of the pixels it comes closer to a perfect picture than all of them did before. Whatever moves is marked, so people and cars drag nothing of themselves along.
- Compute shaders leave out pieces of the city that others hide: about a third of the triangles is left, without a visible difference.
- Compute shaders sort the street lamps into tiles, so that each pixel looks only at those that reach it.
- Shadows get softer the farther off is what casts them.
- Sunny ground and walls light up the shade around them. A compute shader keeps track of that, a little in every frame.
- Petals and leaves fall from the trees, drift with the wind and lie below them.
- Lawns have blades of grass near the camera. A compute shader picks the tufts that are in view.
- Low creepers grow over crumbly soil in the beds.
- The fountains in the gardens run, except in snow.
- Crowns of trees farther off show clumps of leaves instead of a smooth ball.
- Light, fog and glass share one pass, and by moonlight shadow maps are drawn a third as often: 12 to 26 % less work at night.

## Speed

Milliseconds for a frame on software drivers, four processor cores. Nothing has run on a real graphics card or a phone yet.

| | Original | Port |
| --- | --- | --- |
| Chromium's own driver, street, 480 x 270 | 1586 | 864 |
| Chromium's own driver, night, 480 x 270 | 1982 | 905 |
| A faster driver, average of the 16 views, 960 x 540 | 310 | 244 |

The port's numbers include all that has been added, and every pixel is drawn in each frame. The page and the wallpaper draw fewer.

The wallpaper on a screen of 1080 x 2400, on the faster driver:

| Quality | Size of the picture | Pixels drawn | One frame | Graphics memory in use |
| --- | --- | --- | --- | --- |
| low | 792 x 1762 | 0.35 million | 179 ms | 178 MB |
| medium | 1038 x 2308 | 0.65 million | 270 ms | 234 MB |
| high | 1080 x 2400 | 1.2 million | 407 ms | 297 MB |

- When frames come late, it draws 28 % fewer pixels, up to three times over, and tries more again after a while. That takes a third off the time of a frame and cannot be seen happening, as earlier frames go on being used.
- It is ready after 3 seconds, nearly all of it for compiling shaders and baking textures. The app keeps the compiled shaders for the next start, where the phone's driver takes part.
- The processor needs about 1 ms for a frame, and up to 3 ms more when a stretch of the city is built, where the original takes up to 22.
- 9,000 frames at a stretch, through all hours and weathers and with changes of size and quality, ran without a failure and without growing: the scene itself keeps 13.5 MB.
- `MemoryHints::MemoryUsage` is right for a wallpaper. With the default, wgpu holds on to 480 MB once the highest quality has been used.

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
- Page: after a slow spell it never got sharp again, on screens with 50 Hz or slightly more than 100 not at all; after a jump to another place, people hung in the air for a second until the place had appeared around them, and halls were too dark at first.
- Later: people and tables of cafes inside columns and shafts; the place one has just left mirrored in the ground for a moment; footprints in the snow that looked like a brown streak; a zip on the back of jackets; street lamps that all jumped at once when mist drew in; black holes in hedges; ferns and palms like folded paper; umbrellas left open inside the halls; people whose feet sank into the stairs there; white specks and fringes on the polished floor. Trees on the pavement stand in iron grilles instead of squares of mud.

## Next

- See whether an Adreno 830 (Android 17, compiler E031.47.18.56) shows all of it now. It plays there since the app goes on without a refused shader, but two things were wrong, neither of which a software driver does:
  - It refused `stones` and `road` (ERROR_UNKNOWN). A constant vector indexed by the counter of a loop was not the reason: without it they were refused all the same, and `grass` was not. What sets the two apart from all other textures is `scatter()`, two loops, called in a third one. The three layers are now written out.
  - Buildings and ground were missing without any error. The phone has since said: the lists are right, the same pass draws the city well when it is told directly how many corners there are, and draws nothing when the count comes from a buffer (`draw_indexed_indirect`). Copying lists or calls first, handing the work over in two parts, and no list of corners at all changed nothing. Nobody knows why. Five other scenes draw that way on the same phone; what differs is that they repeat a small shape many times, while here each call is a single large one.
  - So the card is always told to draw all faces, and the lists put those left out in one point, so that nothing comes of them. `proof.rs` looks at one of the first frames, in which the picture is drawn without lists: both lists, and the pixels drawn from them and directly. The wallpaper app tells what was odd. Once the phone has nothing to say, `proof.rs` can go. The grass still takes its count from a buffer, in the way of the other scenes: is it there on the phone, on a walk past a lawn?
  - The light of street lamps and headlights was blue and violet, while the lamps themselves were right. Only `lamp_light.wgsl` makes it, and it passed two structs to a function, one with a `bool` between numbers. Now it has plain vectors. Whether that was it only the phone can tell.
  - `stones` and `road` are accepted now.
- One shader for every material, 285 KB of SPIR-V, was taken for the cause at first and is now four, of about 130 KB at most, with the same picture. It may not have been needed.
- Try it on a real phone and a real graphics card, and in Firefox and Safari. So far it has only run on software drivers. Vulkan's validation layer finds nothing wrong with it, in all three qualities and through jumps and changes of size, and no data races.
- People on the stairs of the halls take the ordinary walk, tilted: 0.7 m a step on treads of 0.43 m. They need a gait of their own, one tread at a time (`gait.rs` and `js/gait.js`).

## Tried and left out

- Finding things and people that buildings hide, as is done for the city itself: saves a few percent at most.
- Simpler models when fewer pixels are drawn: saves next to nothing.
- Dust in the sunlight of the halls: from the middle of a hall the beams overlap to a haze.
- A thread for building the city: scenes must not have threads of their own, and building has become fast enough.

## Blocked

Nothing.
