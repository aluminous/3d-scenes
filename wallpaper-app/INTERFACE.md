# What a scene offers the wallpaper app

A scene goes into the app as a plain Rust library crate (its *core*) with four calls. The app does everything else: the window, the graphics device, the drawing thread, pacing, pausing, sensors, settings screens. Nothing needs to be shared: names and types are yours, because the app keeps a small adapter per scene that maps them.

```rust
// Called once, off screen. May take a few seconds.
async fn new(device: wgpu::Device, queue: wgpu::Queue, format: wgpu::TextureFormat, quality: u32, first: &Input) -> Scene;

// The window's size in pixels, pixels per dp, and quality. Returns the size to draw at; smaller is stretched for free.
// Called before the first frame, on rotation, and when quality changes. The share below stays as it was, 1 at first.
fn resize(&mut self, width: u32, height: u32, density: f32, quality: u32) -> (u32, u32);

// Draws fewer or more pixels from now on. Returns the size to draw at, like `resize`. Called between any two frames.
fn scale(&mut self, share: f32, native: bool) -> (u32, u32);

// Draws one frame into the view and submits it. The app presents it.
fn frame(&mut self, target: &wgpu::TextureView, input: &Input);
```

`quality` is 0 low, 1 medium, 2 high. A core that cannot change it after `new` is simply made again; say so. `Input` is everything that can change between frames. Take what suits the scene and ignore the rest:

| Field | Meaning | When there is none |
|---|---|---|
| `dt: f32` | seconds that have passed in the scene since the last frame, 0 to 0.1; never the time spent hidden. Smaller than on a clock while the app lets a wallpaper come to life by and by. Exactly 0 on the first frame after being hidden: a good moment to jump or start over | |
| `hour: f32` | time of day, 0 to 24. Can jump | |
| `settings: [f32]` | the scene's own settings, in the order its `scene.json` lists them | defaults |
| `page: f32` | home screen position, 0 first to 1 last | 0.5 |
| `tilt: [f32; 2]` | how far the phone is turned from how it is usually held, smoothed, -1 to 1: right edge down, top edge back | 0, 0 |
| `down: [f32; 3]` | where gravity pulls, shaking included, in g, on screen axes: right, up, out of the screen | 0, -1, 0 |
| `touch: Option<[f32; 2]>` | first finger, 0 to 1 from the top left | None |
| `moves: controls::Moves` | what was done by hand since the last frame, see below | `on` is 0 |
| `gsr2: bool` | GSR 2 is switched on, see below. Stays as it is for as long as the scene lives | false |

`tilt` is for shifting a view, `down` for water. `page`, `tilt` and `down` are extras: the scene must look right without them, and some launchers never send `page`.

**By hand.** On the scene's own page, and in the window on a Mac, somebody may want to look around, and `moves` says what they do, in the same terms for every scene: [`controls`](../controls/README.md) at the top of the repository. `moves.on` is 0 on a home screen, where fingers are for the icons: there the scene plays as ever. Where it is 1, it may still play by itself until a hand does something, but must not pull the view out of that hand, and goes where a setting says once that setting changes.

**How much to draw.** The app decides how much, the scene decides how. Only the app knows whether a phone is slow, warm or on battery saver, whether something lies over the wallpaper, or whether a frame was left out on purpose; so it measures the frames, and a scene must not judge from `dt` how fast the phone is. It says so in one number:

- `share` is a share of the resolution, along an edge, from 0.2 to 1. At 1 the scene draws what it finds best for its quality. With `native` somebody chose it by hand, and it is a share of the window's own resolution, without any limit that the scene has set itself.
- The scene knows best where fewer pixels hurt least: it may shrink only the costly passes and fill in the rest (then the size it returns stays as it is), or return a smaller size, which the display stretches for free. `controls::detail(share)` says how much small detail to leave out along with that, where geometry is what costs.
- It changes while people watch: nothing may jump, no camera, no time, and nothing may be built again but the pictures drawn into. History that no longer fits may start afresh.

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
  "uses": ["hour", "tilt", "down", "page", "touch", "look", "zoom", "walk", "fly", "resolution", "rays", "gsr2"],
  "settings": [
    { "name": "Wind", "from": 0, "to": 1, "default": 0.4 },
    { "name": "Season", "choices": ["Spring", "Summer", "Autumn"], "default": 1 }
  ]
}
```

`uses` lists the inputs the scene reads, `rays` if it can trace them, and `gsr2` if it can use that. Four words say what can be done by hand: `look`, `zoom`, `walk` (the app shows a thumb stick) and `fly` (buttons for up and down); the app leaves out controls and sensors that nothing uses. `color` fills the screen while the scene loads. At most 16 settings: a slider gives its value, a choice gives its index. Quality, frame rate and time of day are the app's own settings.

`benchmark` can be left out. It is for a scene that traces rays and wants to know what each part of that costs: a further comparison on the app's benchmark page.

```json
"benchmark": {
  "name": "Parts of ray tracing",
  "parts": ["mirrors", "people"],
  "cases": [{ "name": "No rays", "hour": 15 }, { "name": "Mirrors", "hour": 15, "with": ["mirrors"] }]
}
```

A case without `with` traces no rays, any other does only what `with` names. The scene is told what to leave out: a bit in `extras` for each part, in their order, from `PARTS` in `adapter/abi.rs` on. Its adapter has to list these bits in `EXTRAS`.

A working example: [`scenes/test`](scenes/test) (core, adapter and files).
