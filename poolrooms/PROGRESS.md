# Poolrooms: progress

**Where it stands** (1 January 2027): finished, as far as that can be told without a graphics card. The maze with its 29 kinds of rooms, its light, water and slides, the stroll and the slideshow, the web page, the wallpaper in the app, and the programs that take pictures all work on software drivers, the app in an Android emulator. **No graphics card, no phone and no Mac has ever drawn it.** So nobody knows how fast it is, whether every driver takes its shaders, or how it feels to walk there at a steady pace.

## First, with a graphics card

1. **Speed.** `cargo run --profile quick -p native -- OUT a:kind=Columns,frames=60` says how long each pass takes. On a phone, run the app's benchmark. If light takes too much of a frame while one walks, lower `pace` in `core/src/scene.rs`, the number of rays a second: rooms then get their light later. If a frame is slow while nothing moves, look at the nets of light (`nets`, in the same table) and at the scene itself.
2. **Is there light?** If rooms stay dark on a phone, its driver refused a shader, and the app's message names it. `spread` hands light on through the air, `gather` measures it on surfaces, `glint` what comes by way of the water, `smooth_out` and `finish` take the grain out. The shaders avoid all that is known to go wrong (`../wallpaper-app/SCENES.md`), but only a phone can tell.
3. **Is a ride smooth?** A slide leads to another level, and the light there is worked out while one slides, with three times as many rays a second as while one walks. Inside the tube neither rooms nor water are drawn, so there should be time for it. A ride takes about 10 seconds if the card keeps up, and goes on for longer if it does not.
4. **Does it stutter while one walks?** Meshes of new rooms are built on the processor, one piece of 10 × 10 m a frame.

## Checked

| What | How | Result |
|---|---|---|
| No place stops the program | all 102,487 blocks that the slideshow can show, laid out and furnished, and 2,000 of them built | none does. Before, 12 of 400,000 did |
| One can get everywhere | 200 blocks, from every room to every other and on to the next block | yes, and to a slide, too |
| Every opening can be walked through | 333,410 ways through those of 2,400 blocks, without having to swim | yes |
| No gaps in walls | 8.9 million rays over 12 levels, from places where one can be | none gets out |
| The graphics card and the processor see the same maze | the same million rays on both | none differs |
| Rings of tile around round openings are whole | 12,363 rings, against ceilings, vaults and walls beside them | all of them |
| Toys float free | 21,186 of them on 6,400 blocks, where they begin, and after they have drifted for 40 seconds | none is in a wall, a pillar, a slide, a rope, a ladder or another toy. 22 find no room in their pool, and are not shown |
| Nothing hangs in the air | 259,403 lamps, 11,645 ladders, 3,364 lifebuoys, 1,536 ropes and 892 loungers on 4,800 blocks | every lamp is in a wall, with nothing in front of it, and the others stand, hang and float where they should |
| Strolls | 1,400 of 10 minutes | nobody gets into a wall, or stands still for longer than 2.2 seconds. They come through 19 to 60 rooms, 38 as a rule, and mostly take two slides |
| | 12 of them, by what they look at | near walls 11 % of the time; 4 % of it in deep water |
| | 267 that begin with the drop out of a slide | everybody gets out of the water, within 20 seconds |
| What pictures show | 600 first pictures of a wallpaper, and 600 of a slideshow | 28 and 29 of the 29 kinds of rooms. Sun in 24 and 22 %, slides in 18 and 14 %, dark rooms in 3 and 5 %. Toys in 6 % of a slideshow |
| Long use | an hour of strolling, down to the 13th level, and an hour of pictures, some 220 of them, both at low quality; memory read every two minutes | it stays level: on the card 68 to 71 MB, up to 111 during a ride, and 101 to 122 with pictures; the program some 430 and 390 MB |
| Rust and the shaders agree on the data they share | field by field | yes |
| All kinds of rooms | pictures of each looked at, wide and upright, some at every quality, searched for stray pixels | what was wrong is repaired |
| The page | `tools/page.mjs`: 47 checks of every key, finger and control, in Chromium | all pass |
| The app | `wallpaper check`: odd sizes, hours, settings, hands, other shares of the pixels. Its own library, built on Linux and played through the app's calls. `android/build.py --check` | all pass |
| | the built app in an Android 14 emulator, at low quality: its page, the drawer, a finger that turns the view, and as wallpaper | it draws what a computer draws. With the screen off it takes no time of the processor. Updated or ended while it is the wallpaper, it comes back by itself, in another place |

Not checked: a whole day of use, HDR on a screen that has it, and the size of the pieces that phones compile.

## Speed and memory

On a software driver with four cores, medium detail:

- A frame of 623 × 1385 pixels takes 137 to 169 ms, depending on the room. Nets of light take 47 to 50, the rooms 48 to 73, what lies under water 8 to 30, the picture upside down 5 to 10, glow 8, the last step 6. The processor needs 0.5 ms.
- Beside the other scenes, at 540 × 1260 pixels, with what they take on a phone with an Adreno 830 at medium detail, where that is known:

| Scene | software driver | phone |
|---|---|---|
| unfinished city | 117 ms | 25.7 ms |
| cube of sea | 158 ms | 18.3 ms |
| **poolrooms** | **166 to 205 ms** | |
| tabletop city | 232 ms | 9.1 ms |
| overgrown yard | 264 ms | 11.7 ms |
| windy hill | 288 ms | 28.7 ms |
| archipelago | 399 ms | 25.2 ms |
| six forests | 1,250 ms | 19.7 ms |

The two columns hardly go together, so this is no forecast. It only says that the scene is not heavier than the others.

- Graphics memory on a page of 1080 × 2400 pixels: 87 MB at low quality, 133 at medium, 220 at high (windy hill: 150, 210, 345).
- The page has 0.9 MB to download, 0.35 when the server packs it. It has no pictures and no models.

## Choices made

- **Light is worked out while one walks.** An endless maze cannot be stored, and a small one that repeats would not be worth exploring. Every piece of it is lit once and keeps its light as long as it is near.
- **Everything is a whole number of tiles.** No tile is cut to fit, except beside the ring around a round opening. That is what makes it look laid instead of painted on. Sizes follow from it: a door is 8 tiles wide, an arch 10, and a column just so thick that a whole number of tiles goes around it.
- **All water is at one height.** So two pictures are enough for all pools in sight: one of what lies under water, one of what stands above it.
- **A maze, not chance.** Streets with a coloured band lead to landmarks, and no landmark lies beside one of its own kind, so one can find back. What makes one go on is off the streets: rooms get darker there, and at the end is sometimes a bright one, a slide, or something that floats.
- **Things to find are rare:** about one room in 30 has something. With more of them they would be furniture. Rooms with toys have views of their own, so the slideshow liked them too much; it remembers now when it last showed one, as it does for kinds of rooms, for dark and for sun.
- **Slides only lead down,** and nobody comes back up. The page can take one elsewhere at any time.
- **A slideshow keeps two places ready:** the next picture is built and lit out of sight, and then the one gives way to the other.
- **Walls mirror the room only at high quality.** Each pixel follows a ray through the maze for that. Floors and water do it at every quality, from a picture of the room upside down.
- **Nobody is there,** and nothing hunts anybody. What is uneasy about it is left to dark doorways.
- No sound yet. In the app no scene has any, though the pages of five others do.

## Good to know when changing something

- Surfaces lie at whole heights. A limit in a shader must lie between two of them: one that lay at exactly the height of the benches made them flicker.
- Where a surface covers only part of a pixel, what is worked out for its middle can lie beside the surface. Light and height are taken from inside it (`centroid`), or walls take on colours along their edges.
- Light is never quite the same twice, but for 1 or 2 of 255: each place takes it from its neighbours in whatever order the card gets to them. So pictures cannot be compared to the last bit.
- Paths keep away from the edges of pools (`Route::next`). Without that whoever turned a corner at one fell in, and who swims along one bobbed in and out: one climbs out only where one wants to go there (`beside_ledges` in `walk.rs`).
- A path has heights, those of the feet that take it. What is above a step is no floor, however flat.
- Only fronts are drawn, and the order of its corners tells which side of a triangle that is. `weave` in `mesh.rs` takes care of it, and `tests/holes.rs` looks at it.
- What is smaller than a pixel must fade before it gets there: joints, the rounded edges of tiles, and what steel tubes mirror. A lamp that is hit in one pixel and missed in the next twinkles as soon as somebody walks.
- A new room must not count on where its doors are, and may be turned and mirrored. `rooms/mod.rs` says what it is given.

## What could come next

- Sound on the page: drips, a low hum, an echo as long as the room is large.
- Steam over a warm pool, and rain on a skylight.
- More landmarks. Nine kinds are enough for an hour; `rooms/large.rs` and `rooms/halls.rs` show how they are made.
