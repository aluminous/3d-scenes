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

## In progress

- Code review by four reviewers who had not seen the code: water, renderer, generated geometry, sky and web shell.

## Next

- Fix what the review finds and is clear-cut; list the rest here with its trade-offs.
- Measure each pass and each stage of the start-up, then make the dearest ones cheaper for the same picture.
- After that: the calls that `../wallpaper-app` makes, and a way to look around without walking.

## Blocked

Nothing.

## Choices made

- The core crate holds no browser code, asks for no optional graphics features and stays within WebGPU's default limits.
- Everything is generated at the start. The only picture in the folder is the one behind the loading bar.
