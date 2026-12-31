# Progress

State of 28 December 2026. The port to Rust and WebGPU is finished: it matches
the first version, is faster than it, was reviewed by fresh eyes three times, and
is in the wallpaper app. Nothing is blocked. What is where, and how to build it,
is in [README.md](README.md).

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
| Time per frame in Chromium, camera still | 1 | 1.05 | 0.64 to 0.69 |
| The same, camera moving | 1 | 1.02 | 0.65 to 0.69 |
| Until the page stands | 3.8 s | | 1.3 s |
| Memory that the page keeps | | 198 MB | 104 MB |
| Graphics memory, as a wallpaper on 1080 x 2340 | | 138 MB | 110 MB |

A range comes from two runs: the machine is shared, so its speed varies a little.
What remains of the difference in the picture lies along edges, a pixel here and
there. No gap is known that shows. The processor needs a bit more than a
millisecond per frame.

## Done

- The port: city, engine, shaders, page. The core knows nothing of browsers.
- What WebGPU gives: strokes are looked at once in a compute pass and drawn with
  one indirect draw, every pixel is shaded once, whole flocks fly on the
  graphics card.
- New in the port: the flocks, and station clocks that tell the time.
- As a wallpaper: time of day, home screen and tilt, all optional. It draws at
  whatever share of its resolution the app asks for, and only the size changes.
- In the app the city can be looked at and flown through by hand, as on the page,
  and the keys are those of every scene. The arrows used to turn the sheets, which
  1 to 9 do now, and the flip-book moved from F to B.
- Bugs of both versions fixed in both: craft that flew through walls or close past
  a leaning reader, gaps at the edge of the page after a short jump, stray marks
  in the margin, a drawing that began up to a second late, and more.
- Tests of the core, and tools that check pictures, movement and controls in a
  browser. They were made for both versions, so the port could be measured by
  the first one, which is no longer here.

## Next

- Look at it on a phone, then decide on the first two points below.

## Choices made

- The wallpaper starts with the sheet Gate, goes on to the next sheet by itself,
  is white on black at night, and has its border. The flip-book, about eleven
  pictures a second, is off: it saves power, but is a matter of taste.
- Moving between home screens moves the eye sideways and turns it a little.
  Tilt does the same, less.
- Without its border the page has no frame at all, so nothing shows there that the
  keyboard is on the picture. The page remembers this choice for the next visit.
- Browsers without WebGPU get a message, not the first version.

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
- In a quick move sideways, something just inside the edge of the page can be
  missing for a frame, if the wall that hid it ended right beyond the edge. In 870
  such frames at most 13 of 288,000 pixels differed. To follow it up would mean 1
  to 9 % more to draw. The same may happen in a fast turn; that was not measured.
- On the page, after some twelve days of flying without a stop, time moves on in
  steps of 0.06 seconds.
- 98 columns stand wholly below the ground, and one stroke of a landmark has no
  length. Nobody sees them, and without them the dice would fall differently.
- Could not be tried here: a phone with a notch turned upside down, Cmd+W on
  macOS while flying (the key may stick), a window moved to a screen of another
  density.
