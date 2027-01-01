# Strada bianca: progress

Written in Rust on wgpu from the start, so there is no older version to match. `README.md` says what is where and how to build it.

## Needs a person

- **Speed on a real graphics card and on a phone.** Everything so far ran on software drivers, which show whether the picture is right but not how fast a real device draws it. Safari and Firefox are untested too.
- **The wallpaper on a phone.** The library for the app is built and drawn on a computer only. There was no Android SDK or Mac at hand, so not even the app around it is built.
- **A listen.** Nobody has heard the sound yet.

## What it costs

Triangles, as the mean of four frames, since the shadow maps take turns. Graphics memory as wgpu counts it, at the first place.

| Detail | In view | In the shadow maps | Memory |
|---|---|---|---|
| low (phones), 585 x 1266 | 0.6 to 1.3 million | 0.3 to 0.8 million | 278 MB |
| medium, 16:9 | 0.8 to 2.1 million | 0.6 to 1.4 million | 508 MB |
| high, 1920 x 1080 | 1.2 to 3.1 million | 0.9 to 1.9 million | 629 MB |

Most of it is grass and wheat on the plain, and trees in the wood. The processor needs 2 to 3 ms a frame in the browser. A visitor downloads 22 MB of pictures and 1 MB of program. The page is there after 12 to 13 seconds on four cores with a software driver.

## Done

- The land: the plain with its fields and the farm, the green hill, rough pastures, and a wooded valley that leads to the waterfall. At first the fall stood right beside the meadow, which looked put on; now 700 m of pasture and wood lie in between, and from the plain it shows only far off, at the head of its valley.
- The track with its wheel ruts, the farm's drive with cypresses, fences, poles with wires, a cycle path sign, bales of hay, a bicycle at the fence and a bench by the pool.
- Grass, wild oats, brome and wheat; poppies, daisies, cornflowers, buttercups and white umbels; oaks, elms, olives, poplars, cypresses, pines, firs, broom and bushes. Leaves keep their true size at every distance; at first a crown farther off looked like a few leaves as large as plates.
- The rock wall with ledges that follow its beds, the waterfall with single strands in it, mist that drifts, a rainbow, the pool, and the stream with rapids, wet stones and mossy boulders along its shore.
- The light: sun, clear sky and shade from early morning to evening, graded like film. The colors of sky and meadow were compared by numbers with photographs of such days.
- Eleven places, each composed for wide and for upright screens. Walking, flying, and riding the whole track.
- The bicycle one rides: whoever looks down sees handlebars, bell, brakes, frame, pedals and its shadow on the gravel. It steers, leans and turns round at both ends, and stays where one gets off. No rider shows, no hands either.
- Thin, wispy clouds, off unless one sets them.
- The wallpaper app's calls (`app/`), drawn through them on a computer: several places, the ride, looking down by hand, home screens, tilt, all three qualities, and being made again. Its pictures are half as large as the page's, so right before the eye the ground is a little softer there, which shows at high quality on a large screen.
- The page: the controls that all scenes share, three detail levels, resolution that follows the speed, sound, messages where WebGPU is missing.

## Held off

Worth knowing, but each has a price or needs a real device to judge.

| What | Gain | Why not yet |
|---|---|---|
| Slight blur of what is very close, and glare round the sun | Closer to a photograph | Not tried. The blur is one more pass at full size, which phones would feel |
| Fewer plants where the frame rate drops | A steady rate on weak phones | The page gives up pixels first; whether that is enough only a phone can tell |
| Shadows of the clouds | The light would change as they pass | Such thin ones throw hardly any |
| Swallows, butterflies | More life | Not tried |
| An end for the fence on the green hill | It just stops on the grass | One has to look for it |
| Softer borders where the rock cuts the falling water | They are dark and jagged at the far left of the fall | They show only from close by |

## Choices made

- The core crate holds no browser code, asks for no optional graphics features and stays within WebGPU's default limits.
- Scans give the surfaces, the leaves and petals, and three sorts of boulders. All other shapes are made by code: the land, trees, plants, houses, the rock wall. So little repeats, and the download stays small.
- No scanned or photographed place is copied: the land is made up.
