# What each scene needs before it can go in

For every scene: a Rust core with the three calls of `INTERFACE.md`, `wallpaper/scene.json` and `wallpaper/thumb.webp`. Then the app adds its adapter (about 20 lines). Below is only what goes beyond that.

**Seen** says how much of the scene this list rests on.

| Scene | Port | Seen | Beyond the basics |
|---|---|---|---|
| archipelago | working core on wgpu 31 with its own test app, not pushed | its Android code, in passing | Push it. Its core already has the right calls. Settings: squalls, cloud cover, island seed. `page` turns the view. Its own frame limiter, window and settings code stay behind. |
| cube-of-sea | not started | code on main | `down` drives the water; the page's phone tilt (`motion.js`) belongs in the core, without its browser half. Settings: which cube, and sea state. The yacht has to sail itself or lie still, as there is no steering pad. The water needs float textures it can draw to: use half floats where 32-bit ones cannot be blended or filtered. |
| unfinished-city | not started | code on main | Something has to turn the sheets by itself, as there are no buttons. The title and notes are page furniture and stay out. `page` shifts the view. Settings: night (or follow `hour`), flip-book. Redraws can wait between flip-book steps, which saves power. |
| six-forests | not started | not pushed | About 23 MB of textures: the largest part of the app unless they shrink. Settings: which forest. |
| brutalist-city | not started | not pushed | `page` shifts the view, if it suits. |
| tabletop-city | not started | not pushed | `page` or `tilt` shifts the view, if it suits. |
| windy-hill | not started | not pushed | Settings: wind, viewpoint. |
| tropical-seaside | Rust and wgpu from the start, still being built | not pushed | A way to look without walking: a slow camera path, or fixed views as a setting. |
| shipping-yard | Rust and wgpu from the start, still being built | not pushed | As for the seaside. Its core already takes a time step and an input struct. |

## True for all of them

- **Frame time.** At 30 frames a second a phone has 33 ms for a frame, and a wallpaper should use a fraction of that. Low quality should mean fewer pixels first: `resize` may return a smaller size.
- **Memory.** While Android shows its preview, two copies of a scene run at once.
- **Loading.** The scene's color fills the screen until `new` returns. Baking that takes more than a few seconds is better done over the first frames.
- **App size.** Each scene adds its wgpu (3 to 6 MB) and its assets.
