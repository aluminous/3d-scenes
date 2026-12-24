# Progress

State of 24 December 2026. The port to Rust and WebGPU is finished: it matches
the first version, is faster than it, was reviewed by fresh eyes, and is in the
wallpaper app. Nothing is blocked. What is where, and how to build it, is in
[README.md](README.md).

## Needs a person

- **A real phone and a real graphics card.** Everything here was drawn in
  software, which shows which of two versions is faster, but not how many
  frames a second anyone will see.
- Safari and Firefox. The port has only run in Chromium.

## How close, how fast

| | First version | Port, at first | Port, now |
|---|---|---|---|
| Difference in the picture, mean of 46 views | | | 0.4 of 255 |
| Pixels off by more than 16 of 255 | | | 0.18 % |
| Time per frame in Chromium, camera still | 1 | 1.05 | 0.64 |
| The same, camera moving | 1 | 1.02 | 0.65 |
| Until the page stands | 3.8 s | | 1.3 s |
| Memory that the page keeps | | 198 MB | 104 MB |
| Graphics memory, as a wallpaper on 1080 x 2340 | | 138 MB | 110 MB |

What remains of the difference lies along edges, a pixel here and there. No gap
is known that shows. The processor needs a bit more than a millisecond per frame.

## Done

- The port: city, engine, shaders, page. The core knows nothing of browsers.
- What WebGPU gives: strokes are looked at once in a compute pass and drawn with
  one indirect draw, every pixel is shaded once, whole flocks fly on the
  graphics card.
- New in the port: the flocks, and station clocks that tell the time.
- As a wallpaper: time of day, home screen and tilt, all optional.
- Bugs of both versions fixed in both: craft that flew through walls, gaps at the
  edge of the page after a short jump, stray marks in the margin, and more.
- Tests of the core, and tools that check pictures, movement and controls of
  both versions in a browser.

## Next

- Look at it on a phone, then decide on the first two points below.

## Choices made

- The wallpaper starts with the sheet Gate, goes on to the next sheet by itself,
  is white on black at night, and has its border. The flip-book, about eleven
  pictures a second, is off: it saves power, but is a matter of taste.
- Moving between home screens moves the eye sideways and turns it a little.
  Tilt does the same, less.
- Browsers without WebGPU get the first version.

## Tried and left out

- Dropping unseen faces in a compute pass: about 170 lines, and no gain in
  software. A phone may tell otherwise.
- Shaders in half precision: no gain in software. The same holds.
- Choosing what to draw on the graphics card: the processor needs so little time
  for it that there is nothing to win.
- Drawing only what lies within the border: at most 4 % fewer groups.
- Shaders without bounds checks, and compiling them on several threads.

## Held off, with reasons

- Trains run through a tower or a bridge at 21 places. Mostly it looks like a
  tunnel, and it is small on the page. A fix would throw the dice anew for nearly
  every bridge, so the city would change.
- A sheet that is chosen while the wallpaper is out of sight is still rubbed out
  for a second when it comes back. Taste.
- After the loss of the graphics card the page comes back with the sheet and the
  colors, but not with the place one had flown to. Rare.
- On the page, after some twelve days of flying without a stop, time moves on in
  steps of 0.06 seconds.
- 98 columns stand wholly below the ground, and one stroke of a landmark has no
  length. Nobody sees them, and without them the dice would fall differently.
- Could not be tried here: a phone with a notch turned upside down, Cmd+W on
  macOS while flying (the key may stick), a window moved to a screen of another
  density.
