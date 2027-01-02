# What is particular about each scene

All twelve are in the app. Each has a Rust core with the four calls of `INTERFACE.md`, `wallpaper/scene.json`, `wallpaper/thumb.webp`, and an adapter of its own in `scenes/`. Below is what goes beyond that.

| Scene | What is particular |
|---|---|
| archipelago | Settings: squalls, clouds, their height, islands. `page` and `tilt` turn the view. |
| cube-of-sea | It brings the four calls itself (`core/src/wallpaper.rs`), with `down`, `tilt`, `page` and `touch`. Settings: which cube, sea, yacht, zoom. A change of quality makes the scene again. |
| unfinished-city | It brings the four calls itself, with `hour`, `page` and `tilt`. Settings: sheet, turning the sheets, white on black, flip-book, border. The flip-book draws about 11 pictures a second, which saves power. |
| six-forests | It brings the four calls itself (`rust/crates/wallpaper`), with `hour`, `page` and `tilt`. Settings: which forest, view, weather, land. Its textures shrank from 28 to 5 MB. A change of quality makes the scene again. Another land is grown between two frames, so the picture stands still for that long. |
| brutalist-city | It brings the four calls itself, with `hour`, `page` and `tilt`. Settings: fly or walk, speed, weather. New stretches of the city are built between frames, one at a time: watch on a phone whether that shows as a stutter. |
| tabletop-city | It brings the four calls itself, with `hour`, `page` and `tilt`. Settings: place, city, look, view, miniature. A change of quality makes the scene again. Another place or city is built between two frames, so the picture stands still for that long. |
| windy-hill | It brings the four calls itself (`core/src/wallpaper.rs`), with `hour`, `page`, `tilt` and `touch`. Settings: place, wind, ink lines. |
| rolling-dunes | It brings the four calls itself (`core/src/wallpaper.rs`), with `hour`, `page` and `tilt`; on its page in the app one can walk and fly over the sand. Settings: place, wind, dust, look, camera, land (another one each day or week, made on the phone in the background), random time of day. One place, "Endless flight", is a row of flights, and makes land for the next ones meanwhile. On an Adreno 830 with Android 17 it took 7.6 ms a frame at "Slip face" and 16.8 at "Grains" at medium detail, before its last changes (`rolling-dunes/PROGRESS.md`). A change of place loads its land between two frames, 0.1 to 0.4 seconds on a computer. |
| tropical-seaside | It brings the four calls itself (`crates/cove/src/wallpaper.rs`), with `hour`, `page`, `tilt` and `touch`; on its page in the app one can walk and fly. Settings: view, moving between views, camp fire, wind, swell, clouds. A change of quality makes the scene again. It has not run on a phone: its water uses all 16 textures that a shader may have by default, and simulating the surf costs the same at any resolution. After hours out of sight it paints the whole sky in the first frame, which may show as a stutter. |
| italian-countryside | It brings the four calls itself (`app/`), with `hour`, `page` and `tilt`; on its page in the app one can walk and fly. Settings: place (or another each time), riding along the path, wind, clouds. It knows only the day: at night it stays at its latest or earliest hour. Its textures shrank from 22 to 5 MB. A change of quality makes the scene again. It has not run on a phone. |
| poolrooms | It brings the four calls itself (`core/src/wallpaper.rs`), with `page`, `tilt` and `touch`: a finger leaves rings on the water. On its page in the app one can walk. Settings: strolling or pictures, how long each of them stays, bright or dark rooms, waves, haze. A change of quality makes the scene again, at the same place. The maze is built and lit while one walks, one piece of 10 x 10 m a frame, and a scene that opens waits only for the light of what is seen first. It has not run on a phone, and software drivers say nothing about its speed there. |
| shipping-yard | Settings: view, moving between views, rain, wind. `page` and `tilt` turn the head. |

## True for all of them

- **Frame time.** At 30 frames a second a phone has 33 ms for a frame, and a wallpaper should use a fraction of that. Low quality should mean fewer pixels first: `resize` may return a smaller size.
- **Memory.** While Android shows its preview, two copies of a scene run at once.
- **Loading.** The scene's color fills the screen until `new` returns. Baking that takes more than a few seconds is better done over the first frames.
- **App size.** Each scene adds its wgpu (3 to 6 MB) and its assets.

## What phone graphics drivers get wrong

Look here before writing a shader, and first of all when a phone draws something else than the computer. Mesa's software drivers have none of these faults. The phone is always the same one so far, with an Adreno 830 on Android 17 (compiler E031.47.18.56). **Proven**: it went away with just this change. **Guessed**: other things changed as well, or nobody has looked since. Add what you find, whichever scene it is in.

| What one sees | What does it | What to write instead | How sure, and where |
|---|---|---|---|
| Things in the wrong place or infinitely far away, rays that take a second a frame | `unpack4xU8`, when one of the bytes is an index into an array: the bytes above stay on it | Shifts and a mask, `bytes_of` in `folk_rays.wgsl`. `extractBits` and `unpack4x8unorm` * 255 work too | Proven, brutalist city |
| The driver refuses a shader that bakes a texture (ERROR_UNKNOWN), and the texture stays empty | A function with two loops, called in a third one | Write the outer loop out | Proven, brutalist city (`bake.wgsl`) |
| Plants are missing | A loop of 16 steps that reads a texture, in a compute shader | Write the steps out, or do without | Guessed: refusing the shader on a computer gives the same picture, but nobody has looked at the new one on the phone. Windy hill (`sway.wgsl`) |
| Nothing is drawn, and there is no error | A number of corners that comes from a buffer (`draw_indexed_indirect`) with one large shape in each call. Five scenes that repeat a small shape this way are fine | Tell the number directly, and give what is left out no size, or pick on the processor | Proven, brutalist city (`hidden.rs`). Guessed, tabletop city: its trees came back when this, a compute shader and a storage buffer in the vertex shader all went at once |
| Light in wrong colors | Structs handed from function to function, one with a `bool` between numbers | Plain vectors | Proven, brutalist city (`lamp.wgsl`) |
| Lists out of a compute shader are empty | `bool` in workgroup memory | `u32`, 0 or 1 | Guessed: the lists were right afterwards, but that wasn't what kept the picture empty. Brutalist city (`hidden_pieces.wgsl`) |
| Black spots | `pow` of a negative number, which WGSL leaves open | `max(x, 0.0)` first | Guessed, no phone noted. Brutalist city |

From software drivers and from the rules, not seen on a phone:

- A variable that picks from a constant array of vectors: naga makes code of it that strict Vulkan drivers may refuse (tabletop city). The Adreno took it.
- Local variables of a struct type: strict Vulkan drivers may turn them down, as wgpu gives every struct a memory layout (cube of sea).
- Arrays in workgroup memory: SwiftShader once lost the device over them (cube of sea).

**Look there first in castaway cove**, which has not run on a phone: `litter` and `D_TROD` in `materials.wgsl` strew points in three loops within one another, much like the brutalist city's stones and road.

When a driver refuses a shader, the app goes on without what it draws and says so on the scene's page (`README.md`, "When a scene does not start, or lacks something"). `REFUSE=name!` plays that on a computer (`adapter/driver.rs`).
