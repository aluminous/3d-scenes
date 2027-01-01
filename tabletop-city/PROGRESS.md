# Port to Rust and WebGPU: progress

The original page, in JavaScript with three.js, was the reference. Since December 2026 it is only in the history. What is where, and how to build it, is in `README.md`.

**Done; nothing is blocked.** Rays are a trial, see below. What could not be checked: Safari and Firefox. Phones are below and in `../wallpaper-app/PROGRESS.md`. All but the rays was measured without a graphics card.

## On a phone

- **Trees show on an Adreno 830** (Android 17) since 30 December 2026, and wakes begin at the bow: both seen there in a trial build of da777c8. Before that there was not a single tree. Three things set trees apart from all that was there: a compute shader picked them, the card took their number from a buffer (`draw_indexed_indirect`, with which the brutalist city drew nothing on that phone either, see its `PROGRESS.md`), and the vertex shader read their places from a storage buffer. All three went at once, so which one it was is not known. Now the processor picks the trees (`forest.rs`), and they are drawn like vehicles. The pictures are the same on a software driver. Picking takes 0.07 to 0.25 ms a frame at the phone's settings on the computer it was written on; on the phone it has not been measured.

## How close it is

- **Picture**: 41 pictures of all places, looks and lights at 1280 x 800, both versions with the same software driver. On average the port differs by 0.19 of 255, at most by 0.47. The gaps that remain: tree shadows seen from high above have simpler outlines, flecks in falling water lie a little differently, and some trees in the middle distance are finer than in the original. With the improvements below it differs by 0.07 to 0.53 by day and in the golden hour, and by 0.2 to 1.8 at night, when lights were added.
- **Speed**: for ten views the port needs 64 % of the processor time of the original. Before the optimization it needed 94 %. The improvements below cost 1 % on top.
- **Numbers**: the generators of both versions give the same cities, in all six places. What differs is the last digit of single numbers: one corner of two aeroplanes in the islands, one moving thing in the harbour.

| Processor time for one frame, in ms | Original | Port |
|---|---|---|
| River, whole city | 4,474 | 3,162 |
| River, whole city, paper look | 4,458 | 2,910 |
| River, street | 2,326 | 1,310 |
| River, from above | 3,268 | 1,882 |
| River, bridge | 3,240 | 2,046 |
| Harbour, whole city | 4,746 | 2,826 |
| Harbour, port, paper look | 2,278 | 1,508 |
| Mountains, whole valley | 2,720 | 1,730 |
| Mountains, waterfall | 1,008 | 658 |
| Canals at night | 2,668 | 1,844 |
| **All ten** | **31,186** | **19,876** |

- **Memory** of the wallpaper with the settings for phones, river city on a screen of 1080 x 2400: 308 MB on the graphics side, about 280 where the chip keeps the samples to itself, and 32 to 74 MB beside it; while a city is laid, up to 291 MB for a moment.

## Checked

- Traffic, for two simulated hours in each of the 30 cities that the wallpaper offers: nobody waits longer than about three minutes, and at the end vehicles drive 2 % slower than in the first minute.
- A million frames with random settings, window sizes, hours, pauses and odd numbers, on a device that checks every call: no complaint, and memory does not grow.
- The web page in Chromium with a graphics driver in software: every look, light, view, key and link, mouse and fingers, a narrow window and a new city. Browsers without WebGPU, without a graphics device, or that refuse a shader got the original then, and get a message now.
- Every view of the first city of each place in both looks, by eye.
- The core compiles for 64-bit Android phones and for Macs with Metal, and every shader translates for Metal, Direct3D and Vulkan.

## Done

- The generator, the renderer, the web page, the wallpaper calls with home screen position and tilt, thumbnail and settings.
- Optimization: only trees in sight are drawn, each as finely as it needs (picked by the processor since 30 December 2026, see "On a phone"), shadows of all that stands still are kept while the view hardly moves, walls that face away are left out, near things are drawn first (a pixel is painted 1.4 to 1.8 times on average). On phones the blur far from the focus and textures on slanted surfaces cost less.
- Improvements beyond the original: see `README.md`.
- Controls like those of the other scenes, on the page, in the original and in the app: drag or left and right arrows turn, W A S D and up and down arrows move, E and Q go up and down, Shift hurries, Space stops the traffic.
- Review of all Rust code by fresh eyes, in seven parts. What was clear-cut is fixed, in both versions where both had the fault.

## Rays, a trial

On an Apple M5 with 10 graphics cores, macOS 27.3, with wgpu 31.0.1 and its experimental ray queries. `README.md` says what rays find out and how it is made.

| Time for one frame of 2560 x 1600, in ms | Without rays | `sky` | `sun` | `mirrors` | All three |
|---|---|---|---|---|---|
| River, whole city, paper look | 9.5 | 14.6 | 17.0 | 11.2 | 20.3 |
| River, whole city | 10.5 | 15.9 | 18.2 | 14.9 | 24.6 |
| River, street | 9.1 | 12.5 | 14.9 | 10.9 | 17.1 |
| River, downtown | 9.6 | 15.4 | 16.4 | 17.0 | 25.8 |
| River, along the river, golden hour | 10.2 | 15.5 | 18.2 | 15.1 | 24.8 |
| River, street at night | 9.1 | 12.6 | 14.7 | 10.8 | 17.0 |
| River, park, paper look | 9.3 | 13.1 | 16.4 | 10.4 | 17.9 |
| **All seven** | **67.3** | **99.6** | **115.8** | **90.3** | **147.5** |

- **Without rays nothing has changed**: 30 pictures of all places differ from those before by no more than two runs of the same program do (0.02 % of pixels by more than 3 of 255), and a frame takes the same time.
- **Memory**: a program that keeps drawing at this size takes 2.0 GB instead of 1.4. wgpu can pack finished nets more tightly (`compact_blas`), which is not done yet.
- **What it shows**: arches of bridges mirrored whole in the river, where the lens smears the wall over them; glass towers that mirror streets, roofs and each other; mountains upside down in lake and sea; clear shadows by moonlight; deeper shade under crowns and parasols.
- **Brightness**: by day within 4 % of before. In the golden hour 2 to 7 % darker and at night up to 10 %, as less light truly gets down into the streets.
- **In motion**: while the camera moves, pictures differ from settled ones by 0.2 to 0.3 of 255 on average.
- **What is left**: something thinner than a pixel finds no ray of its own and is drawn as without rays. Where shallow water mirrors a glass tower, its fine ribs come out a little grainy.
- **What would make it cheaper**: the sun costs most, up to eight rays for each pixel near the edge of a shadow. Four might do. `sky` could make do with one pixel in sixteen.
- **Tests**: wgpu's device that does nothing builds no scenes for rays either, and then complains that they are missing. The tests let that one complaint pass.
- **Vulkan**: Mesa's software driver (llvmpipe, 26.0.0-devel) draws the same pictures as the M5, in both looks, by day and at night, but for clouds, which differ without rays as well. It showed two faults that Metal had let pass. What comes or goes shrinks to nothing, and Vulkan forbids to put that into a scene: the driver never came back from it. Now it is left out. And rays had no guard against directions that are not numbers. Now they do, which costs about 1 % of a frame.
- **Not tried**: graphics chips other than the M5, phones above all, and Direct3D 12.
- **On an Adreno 830** expect no trouble from `unpack4xU8`, which made rays in the brutalist city read far outside a list there (its `PROGRESS.md`). `rays/met.wgsl` took the layer of a texture out of a number with it until 31 December 2026, and does it with shifts now.

### Baked light

From 1 January 2027: `Traced::BAKED`, see `README.md`. So far only on Mesa's software driver (llvmpipe, LLVM 20.1.2), so **what it costs on a real graphics card is still to be measured**: `native` with `frames=40` and with or without `rays=baked`, or "Show the speed" in the app.

- **Once everything is found** a frame costs the same: the pass `city` takes 436 and 433 ms in `downtown` with it, and 431 and 437 without, all others the same, and no ray goes out.
- **While light is being looked for**, the pass `baking` comes on top, for `Quality::baked` texels a frame with 32 rays each and what these meet. If a card finds that too much, that number is the one to lower. On the software driver, which has no help with rays, 8192 texels take about as long as the whole city; the app takes 2048, and 4096 at high quality.
- **How long it takes**: a page has a million texels. The first time around only 8 rays go out from each, from three times as many texels a frame, so the look is there after some 340 frames, 11 seconds at 30 a second. The three rounds after that take about 100 seconds more, unseen. When the sun has moved by 2 degrees there are four rounds again, a little over two minutes of every eight by the clock.
- **Loading** takes about 0.4 to 0.5 seconds more, to lay out some 180,000 to 210,000 tiles, and 4 MB for each page.
- **How close it comes** to all rays (mean difference of linear colour): downtown 0.021 instead of 0.044 without, the street 0.028 instead of 0.037, the river 0.019 instead of 0.023, hills in the golden hour 0.022 instead of 0.025. What is left is mostly what glass and water mirror.
- **Without rays nothing has changed**: six pictures, by day and at night and in both looks, are the same in every pixel.

## GSR 2, a trial

On the same M5, with the wallpaper's sizes for a screen of 1080 x 2400 with 440 dots per inch. `README.md` says how it is made.

| Quality | Without GSR 2 | With it: drawn | shown | A frame without | with | With rays, without | with |
|---|---|---|---|---|---|---|---|
| Low | 393 x 873 | 236 x 524 | 471 x 1047 | 2.1 ms | 2.1 ms | 4.3 ms | 3.4 ms |
| Medium | 589 x 1309 | 353 x 785 | 707 x 1571 | 3.0 ms | 2.6 ms | 6.4 ms | 4.7 ms |
| High | 785 x 1745 | 471 x 1047 | 942 x 2094 | 4.0 ms | 3.6 ms | 9.1 ms | 6.3 ms |

- **Picture**, at medium quality while the camera moves, compared with one for which twice as many pixels as the screen has were drawn along each edge, with four samples each. Five views differ from it by 1.7 to 5.6 of 255 without GSR 2, by 2.3 to 6.2 with it. They keep 77 to 94 % of its sharpness without, 67 to 87 % with it. So it comes out a little softer; in return edges have no stairs, where the paper look has them otherwise.
- **What it takes**: patterns as fine as the shown pixels ask for, a sharp look-up of the picture before, and the motion of everything that moves by itself. As Qualcomm has it, poles of street lamps vanished while the camera moved.
- **What is left**: the thinnest poles come and go a little, and wheels and legs are soft.
- **Tried without gain**: never forgetting where the distance jumps, or only while things move fast; counting new pixels by how near they are while the camera is slow; patterns as fine as the drawn pixels ask for.
- **Not tried**: phones, for which it is made. The blur costs the M5 as much as painting the city does, and GSR 2 makes that no cheaper; where painting costs more, it saves more.

## Fewer pixels at the app's word

- The wallpaper never adapted its resolution by itself, and still does not: the app gives a share, `Wallpaper::scale` makes the pictures of that size. Trees choose their shapes by the pixels that are shown, so they get simpler along with it.
- With GSR 2, pictures of the size that is shown are kept as long as that size stays, so it has something to go by when the share changes. MetalFX starts afresh then, for its scaler is made for one size.
- **Left out**: fewer people and vehicles at a small share. They are chosen when a city is laid.

## Faults that both versions had, now repaired

- **Traffic** got stuck for good in one of the cities (islands 3) after 10 to 20 minutes: two vehicles that turned left met inside a junction. Now traffic flows for hours in all cities that the wallpaper offers.
- **Vehicles** hopped when changing lanes, at the start of turns and on the harbour's ring road, brake lights flashed for a moment, and lanes drove through each other where wide roads end.
- **People** walked through walls, over water, on roads and inside parapets, blinked, and jumped at the ends of bridges. Along the canals they crossed streets without looking, and vehicles drove through them: 302 times in a quarter of an hour in the first canal city, now 10.
- **Bridges**: pavements hung beside the deck, light strips lay across the roads along the bank, cables of the cable-stayed bridges ended far beyond the bridge.
- **Trees** stood on roads, in houses, in the car park and, where the river bends, beside their strips of grass on the promenade; cable cars drove through treetops and, in most hill cities, through roofs.
- **Boats and ships** sailed over land and through piers, lighthouses and yachts. Their bow waves met far ahead of the bow; now they begin at the stem and follow the hull.
- **Ground**: a mountain road ran in a slot up to 55 m deep, sheets of card stood on roads in the paper look, the waterfront of the canals had holes, the river city's railway ran through the stadium with 33 of 80 numbers.
- **Flicker**: at the foot of terraced houses, on flat roofs and on market stalls.
- **Hanging in the air or sunk**: chimneys, lighthouses, lamps, bus shelters, balcony walls.
- **Views**: the harbour's station and some town halls hid behind the houses in front of them.
- **Renderer**: shadows of the old look after a change, blots, a blurred first frame, stuck keys, memory of old cities that was not given back.

## Held off, with the trade-off

- **Canals: vehicles that turn left still touch a few people** at the corners of narrow bridges, 10 to 27 times in a quarter of an hour in the whole old town. They would have to turn in a wider bow.
- **Hills: some people walk into the stone walls of the expressway's tunnels**, 7 to 46 m of path in half of the cities. It is dark there, and tunnels would need a rule of their own.
- **Trees round churches stand along the map's axes**, so slanted churches have few. A repair changes the random draws and with them much of the canal city.
- **Canals: front steps of houses reach into the pavement**, and people walk through them. The houses would have to change.
- **The camera can enter the domes of city hall and stadium.** Their true heights would darken the walls around them; a second list for the camera alone is about 15 lines.
- **The wallpaper's picture stands still while another city is laid**, here for 0.6 to 1.5 seconds. Laying it on a second thread would hide that, but the generator shares its parts in a way that only works on one thread (`Rc`), so all of it would have to change.
- **Both looks of the ground are always kept in memory.** Keeping one would save 15 to 70 MB on a phone, but a change of look would have to lay the ground again.
- **Small things**: sharp right turns far out in the river city, a few bits of card at road edges, split towers whose canopies overlap by 1 m, wheels in the edge of a promenade, short steep slopes where streets branch off the shore road.

## Choices made

- The generator computes in 64-bit floats and draws its random numbers in the same order as the page. So both could be compared number by number, and a place and a number give the same city in both.
- All houses of a city share one stream of random numbers. A repair that changes how many are drawn would give the tuned cities another face; such repairs are left out and listed above.
- The wallpaper's settings: place, city, look, which view, how strong the miniature effect is. The light is not a setting, since the app passes the time of day.
- Without a position from the launcher the view stays in the middle; without a tilt sensor it does not move.
