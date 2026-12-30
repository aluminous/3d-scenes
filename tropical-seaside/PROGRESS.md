# Castaway cove: progress

Written in Rust on wgpu from the start, so there is no older version to match. `README.md` says what is where and how to
build it.

## Needs a person

- **Speed on a real graphics card and on a phone.** Everything so far ran on software renderers, which show whether the
  picture is right but not how fast a real device draws it. Safari and Firefox are untested too.
- **A listen.** The sound was tuned by measuring its loudness, never by ear.

## Done

- The scene: surf, foliage, sand, clouds, camp, fire, night, floating things, marks in the sand, six views, free walking.
- The web page around it: controls for mouse, touch and keyboard, resolution that adapts to the device, messages where
  WebGPU is missing.
- Code review by four reviewers who had not seen the code: water, renderer, generated geometry, sky and web shell. A
  fifth one went over the changes that came out of it. What was clear-cut is fixed; the rest is under "Held off".
- Faster: 10 to 42 % less time per frame than before the review in twelve views (high quality, software rendering), and
  about a quarter less on the processor. The page holds 36 to 54 MB in memory instead of 89 to 115.
- Plants and props change their level of detail over half a second instead of from one frame to the next, and what is at
  the edge of its range fades in and out.
- Leaves and petals within reach have smooth outlines, and the bushes are in flower from close by too.
- Clouds show more of their billows, and none of them float beside their cloud as loose balls.
- Foam that runs over rocks breaks up instead of smearing into bands.
- Seen from arm's length: whole leaves lie on the sand where faint outlines of them were, gulls and white petals stay
  white with the light behind them, and no guy line of the tent ends in the fire.
- The clock keeps its distance from the buttons at every window size.
- Shadow maps beyond the nearest one take turns and hold only what the view can meet. No shade goes missing while
  walking, or while turning by up to 180 degrees a second at 15 frames a second.

- A wallpaper (`crates/cove/src/wallpaper.rs`): the calls that `../wallpaper-app/INTERFACE.md` asks for, with the six
  views, a slow tour, the camp fire, wind, swell and clouds as settings. Drawn on a computer through the app's own calls:
  views, hours, home screens, tilt, hands, any share of the pixels, a change of quality, and brighter than white. The views
  of the page look the same as before.
- The clock starts over, so nothing gets coarse after hours, and the sea goes on as if nothing had happened.
- A change of resolution keeps the picture so far, stretched, instead of starting with grain.

## In progress

- Nothing.

## Next

- Try the wallpaper on a phone: its speed, and whether coming back after hours, when the whole sky is painted at once, shows
  as a stutter.
- Look at the page in a browser once more: the engine has changed for the wallpaper, and so has the place of its
  `scene.json`. It builds, and Chrome's shader compiler takes all shaders, but it has not run in a browser since.
- Browser checks not repeated on the last build: window sizes with the engine running, and memory. The last change to the
  layout was measured at 18 window sizes without the engine.

## Held off

Worth knowing, but each has a price or needs a real device to judge.

| What | Gain | Why not yet |
|---|---|---|
| Draw light and depth straight into the copy that the water looks through | One full-screen copy less a frame | Touches most of the renderer; only a phone can tell whether it pays |
| Work out the sway of plants once per plant instead of once per corner | Cheaper shadows and plants | Much new code; vertex work is slow in software and may be nothing on a card |
| Leave out every other leaf in the shadow maps | Fewer triangles | Thinner shade: the look of the place depends on it |
| Let palms and trees close by cast the shade of their simpler versions | A quarter fewer triangles in the shadow maps | Tried: palms paint broad stripes on themselves, and trees shade the sand more than their crowns explain |
| Draw the nearest things first | 6 % fewer pixels drawn only to be covered | Tried and counted: too little for the code it takes |
| Keep marks in the sand in 16 bits | 7 MB | Needs packing by hand in two shaders |
| Rounder tops on the tallest clouds | A few of them rise to a point | Tried eleven ways: rounder in one place, a new spike in another |
| Compile the engine while it downloads | A shorter start | The loading bar could no longer tell how far the download is |

## Blocked

Nothing.

## Choices made

- The core crate holds no browser code, asks for no optional graphics features and stays within WebGPU's default limits.
- Everything is generated at the start. The only picture in the folder is the one behind the loading bar.
