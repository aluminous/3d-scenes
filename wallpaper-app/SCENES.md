# What each scene needs before it can go in

For every scene: a Rust core with the four calls of `INTERFACE.md`, `wallpaper/scene.json` and `wallpaper/thumb.webp`. Then the app adds its adapter (about 20 lines). Below is only what goes beyond that.

**Seen** says how much of the scene this list rests on.

| Scene | Port | Seen | Beyond the basics |
|---|---|---|---|
| archipelago | **in the app** | code on main | Nothing. Settings: squalls, clouds, islands. `page` and `tilt` turn the view. |
| cube-of-sea | **in the app** | code on main | It brings the four calls itself (`core/src/wallpaper.rs`), with `down`, `tilt`, `page` and `touch`. Settings: which cube, sea, yacht, zoom. A change of quality makes the scene again. |
| unfinished-city | **in the app** | code on main | It brings the four calls itself, with `hour`, `page` and `tilt`. Settings: sheet, turning the sheets, white on black, flip-book, border. The flip-book draws about 11 pictures a second, which saves power. |
| six-forests | **in the app** | code on main | It brings the four calls itself (`rust/crates/wallpaper`), with `hour`, `page` and `tilt`. Settings: which forest, view, weather, land. Its textures shrank from 28 to 5 MB. A change of quality makes the scene again. Another land is grown between two frames, so the picture stands still for that long. |
| brutalist-city | **in the app** | code on main | It brings the four calls itself, with `hour`, `page` and `tilt`. Settings: fly or walk, speed, weather. New stretches of the city are built between frames, one at a time: watch on a phone whether that shows as a stutter. |
| tabletop-city | **in the app** | code on main | It brings the four calls itself, with `hour`, `page` and `tilt`. Settings: place, city, look, view, miniature. A change of quality makes the scene again. Another place or city is built between two frames, so the picture stands still for that long. |
| windy-hill | **in the app** | code on main | It brings the four calls itself (`core/src/wallpaper.rs`), with `hour`, `page`, `tilt` and `touch`. Settings: place, wind, ink lines. |
| rolling-dunes | **in the app** | its own folder | It brings the four calls itself (`core/src/wallpaper.rs`), with `hour`, `page` and `tilt`; on its page in the app one can walk and fly over the sand. Settings: place, wind, dust, look, camera, land (another one each day or week, made on the phone in the background). One place, "Endless flight", is a row of flights, and makes land for the next ones meanwhile. On an Adreno 830 with Android 17 it took 7.6 ms a frame at "Slip face" and 16.8 at "Grains" at medium detail, before its last changes (`rolling-dunes/PROGRESS.md`). A change of place loads its land between two frames, 0.1 to 0.4 seconds on a computer. |
| tropical-seaside | **in the app** | code on main | It brings the four calls itself (`crates/cove/src/wallpaper.rs`), with `hour`, `page`, `tilt` and `touch`; on its page in the app one can walk and fly. Settings: view, moving between views, camp fire, wind, swell, clouds. A change of quality makes the scene again. It has not run on a phone: its water uses all 16 textures that a shader may have by default, and simulating the surf costs the same at any resolution. After hours out of sight it paints the whole sky in the first frame, which may show as a stutter. |
| shipping-yard | **in the app** | code on main | Its clock wraps and it draws far fewer triangles now, so both wishes are settled. Settings: view, moving between views, rain, wind. `page` and `tilt` turn the head. |

## True for all of them

- **Frame time.** At 30 frames a second a phone has 33 ms for a frame, and a wallpaper should use a fraction of that. Low quality should mean fewer pixels first: `resize` may return a smaller size.
- **Memory.** While Android shows its preview, two copies of a scene run at once.
- **Loading.** The scene's color fills the screen until `new` returns. Baking that takes more than a few seconds is better done over the first frames.
- **App size.** Each scene adds its wgpu (3 to 6 MB) and its assets.
