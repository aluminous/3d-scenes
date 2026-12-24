# What each scene needs before it can go in

For every scene: a Rust core with the three calls of `INTERFACE.md`, `wallpaper/scene.json` and `wallpaper/thumb.webp`. Then the app adds its adapter (about 20 lines). Below is only what goes beyond that.

**Seen** says how much of the scene this list rests on.

| Scene | Port | Seen | Beyond the basics |
|---|---|---|---|
| archipelago | **in the app** | code on main | Nothing. Settings: squalls, clouds, islands. `page` and `tilt` turn the view. |
| cube-of-sea | **in the app** | code on main | It brings the three calls itself (`core/src/wallpaper.rs`), with `down`, `tilt`, `page` and `touch`. Settings: which cube, sea, yacht, zoom. A change of quality makes the scene again. |
| unfinished-city | **in the app** | code on main | It brings the three calls itself, with `hour`, `page` and `tilt`. Settings: sheet, turning the sheets, white on black, flip-book, border. The flip-book draws about 11 pictures a second, which saves power. |
| six-forests | not started | not pushed | About 23 MB of textures: the largest part of the app unless they shrink. Settings: which forest. |
| brutalist-city | **in the app** | code on main | It brings the three calls itself, with `hour`, `page` and `tilt`. Settings: fly or walk, speed, weather. New stretches of the city are built between frames, one at a time: watch on a phone whether that shows as a stutter. |
| tabletop-city | **in the app** | code on main | It brings the three calls itself, with `hour`, `page` and `tilt`. Settings: place, city, look, view, miniature. A change of quality makes the scene again. Another place or city is built between two frames, so the picture stands still for that long. |
| windy-hill | **in the app** | code on main | It brings the three calls itself (`core/src/wallpaper.rs`), with `hour`, `page`, `tilt` and `touch`. Settings: place, wind, ink lines. |
| tropical-seaside | Rust and wgpu from the start, still being built | not pushed | A way to look without walking: a slow camera path, or fixed views as a setting. |
| shipping-yard | **in the app** | code on main | Two wishes for its own folder: its clock (`App::t`) grows for as long as the scene is on show, so it should wrap within a day; and 1.4 million triangles a frame at medium quality is a lot for a phone, so low and medium could draw fewer. Settings: view, moving between views, rain, wind. `page` and `tilt` turn the head. |

## True for all of them

- **Frame time.** At 30 frames a second a phone has 33 ms for a frame, and a wallpaper should use a fraction of that. Low quality should mean fewer pixels first: `resize` may return a smaller size.
- **Memory.** While Android shows its preview, two copies of a scene run at once.
- **Loading.** The scene's color fills the screen until `new` returns. Baking that takes more than a few seconds is better done over the first frames.
- **App size.** Each scene adds its wgpu (3 to 6 MB) and its assets.
