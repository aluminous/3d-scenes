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
| Controls that are the same on the page and in the app | done, see "Controls" in `README.md`. The page has only been tried with a stand-in for the city, not with the real one |
| Rays for reflections, shadows of lamps and light from all sides | a trial, see "Rays": works on an Apple M5, in `native` and in the wallpaper app. Not seen on a phone yet |
| Qualcomm's GSR 2 in place of `steady.wgsl` | a trial, see "GSR 2" |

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

Milliseconds for a frame on software drivers, four processor cores. For a graphics card see "Rays".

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

- When frames come late for the rate that is asked for, it draws fewer pixels, in steps of about a quarter, and tries more again after a while. Page and wallpaper share the code for that, `controls/src/pace.rs`. A step cannot be seen happening, as earlier frames go on being used.
- It is ready after 3 seconds, nearly all of it for compiling shaders and baking textures. The app keeps the compiled shaders for the next start, where the phone's driver takes part.
- The processor needs about 1 ms for a frame, and up to 3 ms more when a stretch of the city is built, where the original takes up to 22.
- 9,000 frames at a stretch, through all hours and weathers and with changes of size and quality, ran without a failure and without growing: the scene itself keeps 13.5 MB.
- `MemoryHints::MemoryUsage` is right for a wallpaper. With the default, wgpu holds on to 480 MB once the highest quality has been used.

## Rays

A trial on an Apple M5 with 10 graphics cores, macOS 27.3, with wgpu 31.0.1 and its experimental ray queries. `README.md` says what rays find out and how it is made.

Milliseconds for a whole frame of 2560 x 1600 in the highest quality, on average of twelve views: streets, a hall, a canal, dusk, night and rain.

| | Every pixel drawn | 45 % of them drawn |
| --- | --- | --- |
| Without rays | 22.7 | 14.8 |
| `mirrors` | 26.1 | 16.8 |
| `lamps` | 27.0 | 16.9 |
| `sky` | 29.8 | 18.4 |
| `bounce` | 23.2 | 15.4 |
| All four | 36.8, from 27 in the hall to 48 at night in the rain | 21.8, from 18 to 27 |

At this size the page draws at most 39 % of the pixels, and the wallpaper 29 %.

- Without rays nothing has changed: no pixel of the pictures in `tools/shots.txt` differs by more than 2 of 255 from before, and a frame takes the same time.
- Memory: a program that keeps drawing at this size takes 1.4 GB instead of 0.95.
- It helps most where the picture itself cannot: canals that reflect what is hidden or beyond the edge, houses in the windows across the street, shadows of people, trees and banners under the lamps, shade below bridges and awnings.
- Light from all sides is truly less than the guess: roughly a quarter less on walls, half on paving. The exposure makes up for most of it; nights come out up to 5 % darker.
- What is left: a little grain at the soft edges of shadows at night, and faint blotches on the shady side of a lorry that drives.
- What would make it cheaper: looking for shadows of lamps only in tiles that have any, or at half size.
- Vulkan: Mesa's software driver (llvmpipe, 26.0.0-devel) draws the same pictures as the M5, by day, at night and in the rain, but only if no ray asks about leaves (`rayQueryGetCandidateIntersection`). With that question in a shader it crashes, even when no ray ever stops at a leaf, so the fault is the driver's own.
- Rays have a guard against directions that are not numbers, over which a graphics chip may stop for good. It costs about 1 % of a frame.
- Not tried: graphics chips other than the M5, phones above all, and Direct3D 12.

## GSR 2

A trial on the same Apple M5. How far pictures made of fewer pixels are from those with every pixel drawn, on average, of 255: a canal, a street at night, the road and a street, while the camera moves.

| | Half as many along each edge | Two thirds as many |
| --- | --- | --- |
| `steady.wgsl` | 2.7 | 2.0 |
| GSR 2 as Qualcomm has it | 4.9 | |
| GSR 2 as it is here | 3.7 | 2.9 |

- So this city's own way comes closer. It keeps note of how well each pixel is known, which GSR 2 leaves out on purpose.
- GSR 2 is quicker: a whole frame takes 8 ms instead of 9 at 1080 x 2400, 11 instead of 12 at 2560 x 1600, with half as many pixels along each edge. What it saves on the chips it was made for, only a phone can tell.
- As Qualcomm has it, sharpened colors may go a little beyond those around them. In the dark that left patterns of dots in all that moved, so here they may not.
- When nothing moves, both flicker about as little.
- Tried without gain: jitter that repeats sooner, counting frames, comparing colors in gamma.

## Choices

- A core library without any browser code (`core/`), a small program that makes pictures and numbers without a window (`native/`), a web shell (`web/`).
- Everything that decides what the city looks like works in 64-bit floats with the same order of random draws as the original, so that both can be compared number by number, not just by eye.
- Shaders are written by hand in WGSL. Browsers without WebGPU get the original page.
- The sound stays in JavaScript (`js/audio.js`), as it is made with the browser's own audio.
- Nothing beyond `Limits::downlevel_defaults()`, no optional features. Rays need both, so nothing else may depend on them.

## Fixed in both versions

- Traffic: the lane next to the camera dried up after ten minutes; endless jams at crossings with a bus stop; a bus that drove through people on the stripes; pairs of people who blocked each other for good; people who got off a bus were invisible.
- Vehicles: cars tilted the wrong way on ramps; lamps and grilles sunk into the body; a boat without a stern; windows, floors and roofs of buses and vans with holes.
- People: some flickered every other frame; umbrellas stuck half closed; a dress one could look into; hair that fell apart from afar.
- City: finned facades with dashes of sky from below; about 1,800 pairs of faces that flickered in one another; pools and climbing blocks swallowed by lawns; street lamps on flyovers that pointed away from the road; parapets, stairs and planters without backs; light on one side of the halls that ran the wrong way round; three kinds of garden that could stop the page.
- Shaders: every window in the halls showed a cafe, whatever the sign said; stray black or white pixels in windows; cracks in the road that cut gaps into others; powers of negative numbers, which some phones turn into black spots.
- Page: after a slow spell it never got sharp again, on screens with 50 Hz or slightly more than 100 not at all; after a jump to another place, people hung in the air for a second until the place had appeared around them, and halls were too dark at first.
- Later: people and tables of cafes inside columns and shafts; the place one has just left mirrored in the ground for a moment; footprints in the snow that looked like a brown streak; a zip on the back of jackets; street lamps that all jumped at once when mist drew in; black holes in hedges; ferns and palms like folded paper; umbrellas left open inside the halls; people whose feet sank into the stairs there; white specks and fringes on the polished floor. Trees on the pavement stand in iron grilles instead of squares of mud.

## Next

- An Adreno 830 (Android 17, compiler E031.47.18.56) shows buildings, ground and the light of lamps as it should since 26 December 2026. Three things had been wrong there, none of which a software driver does:
  - It refused `stones` and `road` (ERROR_UNKNOWN). A constant vector indexed by the counter of a loop was not the reason: without it they were refused all the same, and `grass` was not. What sets the two apart from all other textures is `scatter()`, two loops, called in a third one. The three layers are now written out.
  - Buildings and ground were missing without any error. The phone has since said: the lists are right, the same pass draws the city well when it is told directly how many corners there are, and draws nothing when the count comes from a buffer (`draw_indexed_indirect`). Copying lists or calls first, handing the work over in two parts, and no list of corners at all changed nothing. Nobody knows why. Five other scenes draw that way on the same phone; what differs is that they repeat a small shape many times, while here each call is a single large one.
  - So the card is always told to draw all faces, and the lists put those left out in one point, so that nothing comes of them. `proof.rs` looks at one of the first frames, in which the picture is drawn without lists: both lists, and the pixels drawn from them and directly. The wallpaper app tells what was odd. `proof.rs` stays as a net for other phones. The grass still takes its count from a buffer, in the way of the other scenes: is it there on the phone, on a walk past a lawn?
  - The light of street lamps and headlights was blue and violet, while the lamps themselves were right. Only `lamp_light.wgsl` makes it, and it passed two structs to a function, one with a `bool` between numbers. Now it has plain vectors, and the light is right.
  - `stones` and `road` are accepted now.
- One shader for every material, 285 KB of SPIR-V, was taken for the cause at first and is now four, of about 130 KB at most, with the same picture. It may not have been needed.
- Try it on more phones and graphics cards, and in Firefox and Safari. So far it has run on software drivers, on that phone and on an Apple M5. Vulkan's validation layer finds nothing wrong with it, in all three qualities and through jumps and changes of size, and no data races.
- People on the stairs of the halls take the ordinary walk, tilted: 0.7 m a step on treads of 0.43 m. They need a gait of their own, one tread at a time (`gait.rs` and `js/gait.js`).
- **Rays take about a second a frame on the Adreno 830.** The app's benchmark at 1470 x 1630: neither 18.5 ms, rays 1020, GSR 2 19.2 (turns 17.7 and 20.7), both 1076. Read before the last two turns, so the first two numbers are from one turn each. The processor is busy for 155 to 289 ms of it, against 2.1 without rays. On the M5 rays add about half to a frame, so something in particular must go wrong here. The app's benchmark "Parts of ray tracing" (its cases are in `wallpaper/scene.json`) tells the parts of `Traced` apart. Its first result, by day: getting ready 4 ms, light thrown back 2, reflections 133, light from all sides 792, and at night shadows of lamps 145. All together with nothing but the city to meet: 13 ms. With things and people: 900, and 685 without gaps between leaves. Light thrown back looks only for the city and is quick although the rest is in the scene, too. So it is not the rays, nor what is built, but what they meet.
  - The second result, at 1014 x 2366, says that it is the people. By day without rays 16.0, city alone 25.6, with a thousand things 28.5, with people instead of things **638**, with both 898. Things gathered in one tree for each stretch made no difference (29.8), so that was taken out again. The tree of all people (52,000 triangles, new in every frame, `PREFER_FAST_BUILD`) must be very bad for rays there. Built with `PREFER_FAST_TRACE` it made the driver give up ("Device is lost").
  - The third and fourth results say why. **Corners that hang on two bones come out of `pose_for_rays` in wrong places there**: those that are about half on each at up to infinity (6,022 of 50,838 triangles are more than 1 km off), those almost all on one bone a meter or more off. Corners on one bone are right to the millimeter, compared with the same frame posed on Mesa's software driver. Two corners that hang on different bones with the same share got the very same bits. So it is the blending in `posed` (folk_pose.wgsl) that goes wrong, whatever is blended. Its code gives no reason for that, and nobody has seen it go wrong in the vertex shader. It looks like a fault of the driver's compiler, but that is not proven. A tree with infinite corners in it is met by every ray, hence 638 ms and more, or the driver gives up.
  - With such corners put back (`mended`), all rays with people and things took 64.8 ms by day, where the phone, warm, took 27.5 without rays and 52.2 without people, and 61.8 at night. That proves the cause of the slowness, but it is no remedy: many corners stay a little wrong. It should go.
  - A tree for each person was as fast as one for all (64.8 and 64.3), and slower when built with care (81.5). Taken out again.
  - The fifth result says that it is not the blending: with one corner at a time, both bones in a loop, or both always, other corners went wrong, but as many. All taken out again. In the way as it was, whether a corner is off by more than 1 km depends on nothing but its number `more` (first bone, second bone, share, 0): all with the same number are wrong, or none. Those with a share of 0 are always right. That is what comes out if the second bone is taken as `more >> 8` without cutting off the share, so that `REST` in folk_pose.wgsl is read at 5 + 85 * 256 instead of 5. The vertex shader gets the bytes one by one from the card, and has no such trouble.
  - What naga makes of `unpack4xU8` there is valid and right: a bit cast to four bytes and `OpUConvert` if the card knows bytes, else `OpBitFieldUExtract`. So it seems to be the driver's compiler that loses the conversion when the result is an index into an array. To be proven by the next result.
  - Next to be measured there: the bytes taken out in three other ways (`Bytes` in `rays.rs`, `bytes_of` in folk_rays.wgsl). Right is "0 broken, 0.56 m large, on average 0.11972 m" at 15 h. The rows with all rays use shifts, and nothing is mended there. The simplest way that is right should stay, and `Look`, `mended` and the other ways should go. If none is right, rays leave people out.
  - Whoever takes an index into an array of a shader out of a packed number should not use `unpack4xU8` until then.
  - To draw such cases on Mesa's software driver, the question about leaves has to be taken out of `rays.wgsl` for the test, as it crashes there.
- GSR 2 saves next to nothing on that phone. How both look there is still to be said. If colors are wrong with rays, the structs that go from function to function are the first thing to look at (`Met`, which has a `bool`), as with the lamps above.

## Tried and left out

- Finding things and people that buildings hide, as is done for the city itself: saves a few percent at most.
- Simpler models when fewer pixels are drawn: saves next to nothing.
- Dust in the sunlight of the halls: from the middle of a hall the beams overlap to a haze.
- A thread for building the city: scenes must not have threads of their own, and building has become fast enough.

## Blocked

Nothing.
