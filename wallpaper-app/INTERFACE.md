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

`quality` is 0 low, 1 medium, 2 high. A core that cannot change it after `new` is simply made again; say so, or name the changes that it cannot make. `Input` is everything that can change between frames. Take what suits the scene and ignore the rest:

| Field | Meaning | When there is none |
|---|---|---|
| `dt: f32` | seconds that have passed in the scene since the last frame, 0 to 0.1; never the time spent hidden. Smaller than on a clock while the app lets a wallpaper come to life by and by. Exactly 0 on the first frame after being hidden: a good moment to jump or start over | |
| `hour: f32` | time of day, 0 to 24. Can jump | |
| `settings: [f32]` | the scene's own settings, in the order its `scene.json` lists them; `controls::settings!` gives them names, for a test to hold against the file | defaults |
| `page: f32` | home screen position, 0 first to 1 last | 0.5 |
| `tilt: [f32; 2]` | how far the phone is turned from how it is usually held, smoothed, -1 to 1: right edge down, top edge back | 0, 0 |
| `down: [f32; 3]` | where gravity pulls, shaking included, in g, on screen axes: right, up, out of the screen | 0, -1, 0 |
| `touch: Option<[f32; 2]>` | first finger, 0 to 1 from the top left | None |
| `moves: controls::Moves` | what was done by hand since the last frame, see below | `on` is 0 |
| `gsr2: bool` | GSR 2 is switched on, see below. Stays as it is for as long as the scene lives | false |
| `metalfx: bool` | Apple's MetalFX is switched on, on a Mac. As with `gsr2` | false |

`tilt` is for shifting a view, `down` for water. `page`, `tilt` and `down` are extras: the scene must look right without them, and some launchers never send `page`.

**By hand.** On the scene's own page, and in the window on a Mac, somebody may want to look around, and `moves` says what they do, in the same terms for every scene: [`controls`](../controls/README.md) at the top of the repository. `moves.on` is 0 on a home screen, where fingers are for the icons: there the scene plays as ever. Where it is 1, it may still play by itself until a hand does something, but must not pull the view out of that hand, and goes where a setting says once that setting changes.

**How much to draw.** The app decides how much, the scene decides how. Only the app knows whether a phone is slow, warm or on battery saver, whether something lies over the wallpaper, or whether a frame was left out on purpose; so it measures the frames, and a scene must not judge from `dt` how fast the phone is. It says so in one number:

- `share` is a share of the resolution, along an edge, from 0.2 to 1. At 1 the scene draws what it finds best for its quality. With `native` somebody chose it by hand, and it is a share of the window's own resolution, without any limit that the scene has set itself.
- The scene knows best where fewer pixels hurt least: it may shrink only the costly passes and fill in the rest (then the size it returns stays as it is), or return a smaller size, which the display stretches for free. It can do both: the overgrown yard and the six forests shrink the finished picture by the square root of the share, as their last passes cost the same for each pixel of that. `controls::detail(share)` says how much small detail to leave out along with that, where geometry is what costs.
- It changes while people watch: nothing may jump, no camera, no time, and nothing may be built again but the pictures drawn into. History that no longer fits may start afresh, but it is better to stretch it to the new size, or each change begins with some grainy frames. Whatever measures how bright the picture is should look at one of the same size as before, or the picture gets lighter or darker.

**There is no pause, resume or frame rate call.** Hidden means `frame` is not called. The app paces the frames (30 or 60 a second, fewer on battery saver), so motion must come from `dt` alone, not from counting frames.

## The core must

- be a library with no browser code (`web-sys`, `wasm-bindgen`), no window, no thread, clock or timer of its own. The web page is a separate thin crate.
- use the `Device` it is given, and draw to `format`: `Rgba8Unorm`, holding display-ready (already sRGB encoded) values. On a Mac it is `Bgra8Unorm`. With HDR it is `Rgba16Float` everywhere, still holding values of sRGB; the adapter makes light of them where the window wants that.
- if it has something brighter than white to show: go beyond 1 where `format` is `Rgba16Float`, with `metalfx::brighter` ([`metalfx`](../metalfx/README.md) at the top of the repository). The adapter fits that to what the screen can do (`headroom`), so the scene need not ask.
- work within `Limits::downlevel_defaults()` (compute is fine) or say which limits it raises, and treat every `Features` flag as optional.
- if it can trace rays: do so whenever the device has `Features::EXPERIMENTAL_RAY_QUERY`, and only then. The app asks for that feature only while rays are switched on, and makes the scene again when that changes. Say which limits rays need on top.
- if it can find light with rays once and then only look it up: do so while `BAKED` is in `extras` and `RAYS` is not. The device can trace rays then, too. That is meant to cost hardly more than no rays at all, so nothing may be traced in every frame once all is found.
- if it can draw fewer pixels than it shows and fill in the others with Qualcomm's GSR 2: do so while `gsr2` is true. The app makes the scene again when that changes, so only `new` has to look. Say where its license lies, for the app has to show it.
- if it has such switches: go on where it was when it is made again for one, so that people can compare. That takes two more calls, which the adapter knows as `leave` and `again` (`Core` in `adapter/adapter.rs`): the old scene gives away whatever does not belong to its graphics device, such as the camera, the clock and all that moves, and the new one is made with that. Its first frame has a `dt` of 0 all the same, and must not jump for it. Without these calls a scene begins anew. Both cities have them.
- if it does so, it can let `metalfx::Temporal` do the same while `metalfx` is true. A scene that does not has nothing to do: the adapter gives it a smaller window and lets MetalFX make the picture larger.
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
  "uses": ["hour", "tilt", "down", "page", "touch", "look", "zoom", "walk", "fly", "resolution", "rays", "baked", "gsr2", "hdr"],
  "settings": [
    { "name": "Wind", "from": 0, "to": 1, "default": 0.4 },
    { "name": "Season", "choices": ["Spring", "Summer", "Autumn"], "default": 1 }
  ]
}
```

`uses` lists the inputs the scene reads, `rays` if it can trace them, `baked` if it can bake light with them, `gsr2` if it can use that, and `hdr` if it goes beyond white. Four words say what can be done by hand: `look`, `zoom`, `walk` (the app shows a thumb stick) and `fly` (buttons for up and down); the app leaves out controls and sensors that nothing uses. `color` fills the screen while the scene loads. At most 16 settings: a slider gives its value, a choice gives its index. Quality, frame rate and time of day are the app's own settings.

`begins`, if given, says for how many seconds the scene draws itself before one's eyes until its picture is complete, as the unfinished city does. A Mac lets it finish before the wallpaper comes to rest.

**The common controls** are made from `sections`, `theme` and `live`, which can be left out. They are the same in the app and on the scene's web page. (The two examples here are parts of one file.)

```json
"settings": [
  { "id": "place", "name": "Place", "choices": ["Dune", "Ridge", "Another each time"], "default": 0, "wallpaper_only": ["Another each time"] },
  { "id": "wind", "name": "Wind", "from": 0, "to": 1, "default": 0.4 },
  { "id": "often", "name": "Land", "choices": ["The first one", "Another each day"], "default": 0, "wallpaper_only": true }
],
"live": [
  { "id": "place", "default": 1 },
  { "id": "passes", "name": "Let the day pass", "toggle": true },
  { "id": "land", "name": "Shape", "actions": [{ "id": "generate", "name": "Generate another" }] }
],
"sections": [
  { "name": "Place", "controls": ["place"] },
  { "name": "Weather", "controls": ["hour", "passes", "wind"] },
  { "name": "Terrain", "controls": ["land"] },
  { "name": "Performance", "controls": ["speed", "resolution", "rate", "gsr2"] }
]
```

- `sections` lists the controls by `id`, in the order they are shown. Name them as it suits the scene, and put first what most people want. Every setting then needs an `id`. `hour`, `resolution`, `rate`, `gsr2`, `metalfx`, `hdr` and `speed` are the same in every scene, and only have to be named. So is `motion`, for scenes that use `tilt` or `down`. The build stops if a scene uses `hour`, or one of these two, and does not say where the control for it goes.
- Two names stand for several controls: `hour` for the time of day, and `performance` for detail, resolution, frame rate and the like. What a scene or the app around it does not know is not shown, and a section without anything in it has no tab.
- `theme` has the colors `ink`, `paper` and `accent`, and `round`, how round the corners are in pixels.
- A setting with `"wallpaper_only": true` is not on the page. With a list of its last choices, only those are missing there.
- `live` holds what makes sense only while somebody looks: other sliders and choices, a `toggle`, or `actions`, buttons that do something once. With the `id` of a setting it changes only what it names, so that the page can have another default or more choices. The app takes only `about`, `words`, `unit`, `pictures` and `rows` from there.
- A slider can have a `unit`, such as `"m/s"`, or `words` in place of the number, each with the value up to which it holds: `[[0.3, "Calm"], [1, "Gale"]]`. Choices can have `pictures`, a file beside `scene.json` with a picture for each of them side by side, five wide to three high. With `rows`, the `id` of another control, it has a row of them for each choice of that one. Choices have `"changes": true` if the scene itself says what there is to choose from (`choices(id)` in the page). `"own": true` leaves a place for something that only the page has, such as a map.
- `wallpaper_only` is the other way round: `true`, or the last ones of the choices.

What the page does with that, and what the scene has to answer: [`controls`](../controls/README.md).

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
