# The unfinished city

A vast city in pencil, drawn afresh for every frame. Nine sheets, each with a
camera move of its own, and free flight between them: the city is a tile of
four kilometres that repeats, so one can fly for ever.

<img src="wallpaper/thumb.webp" width="270" alt="A crowd walks towards a great stone ring, with a flock of birds in it, all in pencil">

| Folder | |
|---|---|
| `core/` | The scene in Rust on [wgpu](https://wgpu.rs). It knows nothing of browsers or phones. |
| `web/` | The page around it, for browsers with WebGPU. Others are shown the first version. |
| `wallpaper/` | What the app in [`../wallpaper-app`](../wallpaper-app) lists it by. The calls that the app makes are in `core/src/wallpaper.rs`. |
| `index.html`, `js/` | The first version, in JavaScript and WebGL 2. It stays as the measure of what the picture should look like, and needs no build: serve the folder and open it. |
| `tools/` | Checks for both versions in a browser: pictures, movement, controls. See [its README](tools/README.md). |

## Build

The page, into `web/dist`, to be served by any web server:

    rustup target add wasm32-unknown-unknown
    cargo install wasm-bindgen-cli --version 0.2.130
    web/build.sh

With `wasm-opt` from [binaryen](https://github.com/WebAssembly/binaryen) at hand the page is a fifth smaller.

Pictures without a browser, here sheet 0 after 14 seconds, and sheet 4 in white
on black:

    cargo run --release -p unfinished-city-core --example draw -- shots 1280x720x1 0:14 4:14:n

What a phone would show, from the same calls the app makes:

    cargo run --release -p unfinished-city-core --example wallpaper -- shots 1080x2340 "seconds=14 page=0" "page=1"

Tests, which need a graphics driver, though one in software will do:

    cargo test --release -p unfinished-city-core

Natively, always name the package: the page itself only builds for browsers.

## Controls

The same on the page and in the app, as in [every scene](../controls/src/hands.rs):

| | |
|---|---|
| drag, left and right arrows | look around |
| W A S D, up and down arrows; in the app the left thumb, too | leave the sheet and fly |
| E and Q | up and down |
| Shift | faster |
| wheel, two fingers | look closer |
| Space | time stands still; one can still look and fly |

Only on the page: 1 to 9 choose a sheet, L moves the light, N is night, B the
flip-book, F fills the screen, H hides the lettering, K lists the keys.

While somebody does something, and for 25 seconds after, no sheet turns by
itself. Whoever has flown off is left there until they choose a sheet. As a mere
wallpaper, behind the icons of a home screen, the city only plays.

## How a frame comes about

The whole city is one table of faces, strokes, people and leaves, in groups of
64, which stays on the graphics card from the start.

1. The processor picks the groups worth drawing: on the page, large enough to
   see, and not behind something. What hides what it knows from the distances
   that the graphics card noted down a frame or two ago (`gather.rs`, `veil.rs`).
2. A compute pass flies the flocks of birds and writes them into the table as
   strokes (`flock.wgsl`).
3. **Faces**: which face shows at every pixel. **Surfaces**: every pixel is
   shaded once, with hatching that follows the form, windows, shadows, signs.
4. A compute pass looks at every stroke once, cuts away what is hidden, and
   lists the rest for a single indirect draw (`pieces.wgsl`). **Ink** draws
   them, and the crowd.
5. **Corners** darkens where things meet, **haze** fills the canyons.
6. **Page** puts all of it onto paper, with its grain, the border, and
   everything that the pencil does by accident.

Shadow maps are only drawn anew when the sun or the view has moved far enough,
and the large one a slice at a time. All randomness comes from fixed seeds,
drawn in the same order as in the first version, so both build the same city,
down to the last stroke.

Skiffs, freighters and airships keep to lanes that clear every wall (`lanes.rs`).
Whoever changes the city finds out from the tests whether a lane is blocked, or
whether a camera comes too close to something, and where.

## Where it differs from the first version

- Flocks of birds, up to 2,048 in each, and station clocks that tell the time.
  `FLOCKS=0` leaves the flocks out of `draw`'s pictures.
- As a wallpaper it takes in the time of day (the sun's bearing), the home
  screen that shows, and how the phone is tilted. All of it is optional.
- The wallpaper app says how much of the resolution to draw. The pencil's measure
  goes along with it, so lines stay as wide as they were on the screen, and grain
  and hatching stay where they were. The web page still judges for itself how fast
  the computer is, in `web/page.js`.

Otherwise the picture is the same. Over 46 views, by day and by night, both drawn
in software, a fifth of a percent of all pixels are off by more than 16 levels
of 255, all of them along edges. In Chromium, again in software and on a page of
780 x 1440 pixels, a frame takes two thirds of the time that it takes in the first
version (0.64 to 0.69 of it), and the page stands after 1.3 seconds, not 3.8.
