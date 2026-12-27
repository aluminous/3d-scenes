# What a scene offers the wallpaper app

A scene goes into the app as a plain Rust library crate (its *core*) with three calls. The app does everything else: the window, the graphics device, the drawing thread, pacing, pausing, sensors, settings screens. Nothing needs to be shared: names and types are yours, because the app keeps a small adapter per scene that maps them.

```rust
// Called once, off screen. May take a few seconds.
async fn new(device: wgpu::Device, queue: wgpu::Queue, format: wgpu::TextureFormat, quality: u32, first: &Input) -> Scene;

// The window's size in pixels, pixels per dp, and quality. Returns the size to draw at; smaller is stretched for free.
// Called before the first frame, on rotation, and when quality changes.
fn resize(&mut self, width: u32, height: u32, density: f32, quality: u32) -> (u32, u32);

// Draws one frame into the view and submits it. The app presents it.
fn frame(&mut self, target: &wgpu::TextureView, input: &Input);
```

`quality` is 0 low, 1 medium, 2 high. A core that cannot change it after `new` is simply made again; say so. If one of the scene's own settings changes the size to draw at, the core says so before a frame (`resizes` in the adapter), and `resize` is called again. `Input` is everything that can change between frames. Take what suits the scene and ignore the rest:

| Field | Meaning | When there is none |
|---|---|---|
| `dt: f32` | seconds since the last frame, 0 to 0.1; never the time spent hidden. Exactly 0 on the first frame after being hidden: a good moment to jump or start over | |
| `hour: f32` | time of day, 0 to 24. Can jump | |
| `settings: [f32]` | the scene's own settings, in the order its `scene.json` lists them | defaults |
| `page: f32` | home screen position, 0 first to 1 last | 0.5 |
| `tilt: [f32; 2]` | how far the phone is turned from how it is usually held, smoothed, -1 to 1: right edge down, top edge back | 0, 0 |
| `down: [f32; 3]` | where gravity pulls, shaking included, in g, on screen axes: right, up, out of the screen | 0, -1, 0 |
| `touch: Option<[f32; 2]>` | first finger, 0 to 1 from the top left | None |
| `hand` | how somebody moves the view with their fingers, on the scene's own page in the app only. See below | nothing moves |
| `gsr2: bool` | GSR 2 is switched on, see below. Stays as it is for as long as the scene lives | false |

`tilt` is for shifting a view, `down` for water. `page`, `tilt` and `down` are extras: the scene must look right without them, and some launchers never send `page`.

`hand` is for a view that people can move themselves: one finger looks round, two take hold of the scene, pull it along, and come closer when they spread. On a home screen fingers belong to the launcher, so there it never says anything. Its fields:

| Field | Meaning |
|---|---|
| `fingers` | how many are down: 0, 1, or 2 for two and more |
| `look` | how far one finger went since the last frame, right and down, in parts of the longer side of the picture |
| `pull` | the same for two, at the middle between them |
| `spread` | how many times farther apart those two are than in the last frame; 1 if nothing changed |
| `at` | where the middle between them was when they came down, 0 to 1 from the top left. Another point means another hold |
| `back` | 1 in the one frame after a double tap: show the first view again |

Never let a view that somebody moved show the bare edge of the scene, or the inside of something.

**There is no pause, resume or frame rate call.** Hidden means `frame` is not called. The app paces the frames (30 or 60 a second, fewer on battery saver), so motion must come from `dt` alone, not from counting frames.

## The core must

- be a library with no browser code (`web-sys`, `wasm-bindgen`), no window, no thread, clock or timer of its own. The web page is a separate thin crate.
- use the `Device` it is given, and draw to `format`: `Rgba8Unorm`, holding display-ready (already sRGB encoded) values.
- work within `Limits::downlevel_defaults()` (compute is fine) or say which limits it raises, and treat every `Features` flag as optional.
- if it can trace rays: do so whenever the device has `Features::EXPERIMENTAL_RAY_QUERY`, and only then. The app asks for that feature only while rays are switched on, and makes the scene again when that changes. Say which limits rays need on top.
- if it can draw fewer pixels than it shows and fill in the others with Qualcomm's GSR 2: do so while `gsr2` is true. The app makes the scene again when that changes, so only `new` has to look. Say where its license lies, for the app has to show it.
- never panic on odd sizes, a jump in `hour`, or a changed setting. It can be dropped at any time and made again, for example when Android takes the graphics device back.
- keep running for days: wrap or restart its clock before `f32` time gets coarse (when `dt` is 0, nobody sees it).
- carry its assets inside the crate (`include_bytes!`), as small as looks right: everything adds to one app.

Please use wgpu 31 if nothing speaks against it. Another version works, but needs its own copy of the adapter.

## Two files next to it

`<scene>/wallpaper/scene.json`, and `<scene>/wallpaper/thumb.webp` (about 540 x 960):

```json
{
  "id": "windy_hill", "name": "Windy hill", "about": "One line for the picker.",
  "color": "#7fb2d9",
  "uses": ["hour", "tilt", "down", "page", "touch", "hand", "rays", "gsr2"],
  "settings": [
    { "name": "Wind", "from": 0, "to": 1, "default": 0.4 },
    { "name": "Season", "choices": ["Spring", "Summer", "Autumn"], "default": 1 }
  ]
}
```

`uses` lists the inputs the scene reads, `rays` if it can trace them, and `gsr2` if it can use that; the app leaves out controls and sensors that nothing uses. `color` fills the screen while the scene loads. At most 16 settings: a slider gives its value, a choice gives its index. Quality, frame rate and time of day are the app's own settings.

A working example: [`scenes/test`](scenes/test) (core, adapter and files).
