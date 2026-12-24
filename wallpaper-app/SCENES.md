# What each scene needs before it can go in

For every scene: a Rust core with the three calls of `INTERFACE.md`, `wallpaper/scene.json` and `wallpaper/thumb.webp`. Then the app adds its adapter (about 20 lines). Below is only what goes beyond that.

**Seen** says how much of the scene this list rests on.

| Scene | Port | Seen | Beyond the basics |
|---|---|---|---|
| archipelago | **in the app** | code on main | Nothing. Settings: squalls, clouds, islands. `page` and `tilt` turn the view. |
| cube-of-sea | **in the app** | code on main | Its session still compares three of the cubes with the original and measures speed. Settings: cube, waves, stirring with a finger. `down` drives the water, `touch` stirs it, lifts the yacht, pokes animals and turns the view. |
| unfinished-city | **in the app** | code on main | The sheets turn by themselves, or one stays. `page` turns the head. `hour` can turn the page black at night. The flip-book draws about 11 pictures a second, which saves power (`lasts` in its adapter). The title and notes are page furniture and stay out. A wish for its own folder: with one sheet kept, its clock (`Stage::world`) only grows, so it should wrap. |
| six-forests | not started | not pushed | About 23 MB of textures: the largest part of the app unless they shrink. Settings: which forest. |
| brutalist-city | port begun | its progress note | `page` shifts the view, if it suits. |
| tabletop-city | not started | not pushed | `page` or `tilt` shifts the view, if it suits. |
| windy-hill | **in the app** | code on main | It brings the three calls itself (`core/src/wallpaper.rs`), with `hour`, `page`, `tilt` and `touch`. Settings: place, wind, ink lines. |
| tropical-seaside | Rust and wgpu from the start, still being built | not pushed | A way to look without walking: a slow camera path, or fixed views as a setting. |
| shipping-yard | **in the app** | code on main | Two wishes for its own folder: its clock (`App::t`) grows for as long as the scene is on show, so it should wrap within a day; and 1.4 million triangles a frame at medium quality is a lot for a phone, so low and medium could draw fewer. Settings: view, moving between views, rain, wind. `page` and `tilt` turn the head. |

## True for all of them

- **Frame time.** At 30 frames a second a phone has 33 ms for a frame, and a wallpaper should use a fraction of that. Low quality should mean fewer pixels first: `resize` may return a smaller size.
- **Memory.** While Android shows its preview, two copies of a scene run at once.
- **Loading.** The scene's color fills the screen until `new` returns. Baking that takes more than a few seconds is better done over the first frames.
- **App size.** Each scene adds its wgpu (3 to 6 MB) and its assets.
