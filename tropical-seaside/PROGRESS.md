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

- Code review by four reviewers who had not seen the code: water, renderer, generated geometry, sky and web shell. What
  was clear-cut is fixed; the rest is under "Held off".

## In progress

- Measuring each pass and the start-up again after the review, then the same picture for less where that is cheap.

## Next

- The calls that `../wallpaper-app` makes, and a way to look around without walking.

## Held off

Worth knowing, but each has a price or needs a real device to judge.

| What | Gain | Why not yet |
|---|---|---|
| Draw light and depth straight into the copy that the water looks through | One full-screen copy less a frame | Touches most of the renderer; only a phone can tell whether it pays |
| Work out the sway of plants once per plant instead of once per corner | Cheaper shadows and plants | Much new code; vertex work is slow in software and may be nothing on a card |
| Draw the second shadow map every other frame | Fewer triangles | Shadows of moving leaves would lag |
| Leave out every other leaf in the shadow maps | Fewer triangles | Thinner shade: the look of the place depends on it |
| Keep marks in the sand in 16 bits | 7 MB | Needs packing by hand in two shaders |
| Count time in whole periods instead of seconds since the start | Smooth motion after about ten hours | Matters for a wallpaper, not for a page: do it with the port |
| Compile the engine while it downloads | A shorter start | The loading bar could no longer tell how far the download is |

## Blocked

Nothing.

## Choices made

- The core crate holds no browser code, asks for no optional graphics features and stays within WebGPU's default limits.
- Everything is generated at the start. The only picture in the folder is the one behind the loading bar.
