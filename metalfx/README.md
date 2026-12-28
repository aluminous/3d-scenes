# MetalFX

Apple's MetalFX for scenes that draw with wgpu: it makes a large picture of a small one. The crate is empty but for the names on every other system, so a scene can depend on it without asking where it runs.

- `Temporal` puts many pictures together, each taken from a slightly different spot. It wants to know how far away everything is and how far it has come since the picture before. Scenes that can say so use it in place of GSR 2.
- `Spatial` makes do with the one picture. The wallpaper app uses it for all the other scenes.

`brighter` has nothing to do with MetalFX: it is the bit of shader that every scene needs to go beyond white, see below.

Three things to know:

- wgpu does not let its own commands and others share a command buffer. `run` therefore hands in what the frame has drawn so far, and the rest of the frame goes into a new one. Whatever a scene writes to a buffer after that is only there for the rest.
- The large picture needs the uses in `OUTPUT`.
- Which way the shift and the way point is written at `Shot` and `Seen`, and measured by `tests/pictures.rs`: it draws a pattern that is too fine for the small picture, and only with the right signs is it there in the large one. On a computer without MetalFX these tests pass without a look.

## Brighter than white

A scene squeezes all light into what an ordinary screen shows. `brighter(format)` gives the text to put before its shaders: `above(light)` says how far a light lies beyond what the scene already shows as white, and `brighter(shown, by)` lifts the finished color by that. For every format but `Rgba16Float` both do nothing, so the ordinary picture stays what it was. The result is extended sRGB, where 1 is the white of a page, and goes up to 4 times as much light (`PEAK`). Whoever shows it has to fit that to what the screen has to give at the moment; the wallpaper app does so in `adapter/finish.rs`.

```sh
cargo test -- --nocapture
```
