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

## In progress

- Nothing. Work is paused since 24 December 2026, 22:15 UTC. The version on main is complete and works.

## Next

- Shape the core for `../wallpaper-app/INTERFACE.md`: asked for, not started. On paper its three calls fit. Missing are
  - a thin `wallpaper.rs` that maps them onto `Engine::new`, `resize` and `render`; a change of quality means a new engine;
  - a way to look around without walking: the six views as a setting, or a slow camera path;
  - a clock that wraps, see "Held off";
  - a list of the limits it needs above `downlevel_defaults()`. Today it asks for WebGPU's defaults, and its water uses all
    16 textures that a shader may have;
  - `wallpaper/scene.json` and `wallpaper/thumb.webp`.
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
| Count time and frames in whole periods instead of since the start | Smooth motion after about ten hours, and soft noise after three days | Matters for a wallpaper, not for a page: do it with the port |
| Rounder tops on the tallest clouds | A few of them rise to a point | Tried eleven ways: rounder in one place, a new spike in another |
| Compile the engine while it downloads | A shorter start | The loading bar could no longer tell how far the download is |

## Blocked

Nothing.

## Choices made

- The core crate holds no browser code, asks for no optional graphics features and stays within WebGPU's default limits.
- Everything is generated at the start. The only picture in the folder is the one behind the loading bar.
