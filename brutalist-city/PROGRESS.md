# Port to Rust and WebGPU: where it stands

The original page (`index.html`, `js/`) stays as it is and is what the port is measured against.

| Step | State |
| --- | --- |
| Foundation: plan of the city, modeling kit, people's placement | done, same numbers as the original |
| Streets, buildings, halls, skyline | in work |
| Plants, vehicles, furniture | in work |
| People and their movements | in work |
| Traffic, walkers, sun and weather | in work |
| Renderer and shaders | in work |
| Picture compared with the original, view by view | next |
| Speed compared with the original, same software driver | next |
| Web page around the core | next |
| Review of the Rust code by a fresh pair of eyes | later |
| What WebGPU can do better: compute, indirect draws | later |
| Wallpaper: home screen position, tilt, `scene.json` | later |

## Choices

- A core library without any browser code (`core/`), a small program that makes pictures and numbers without a window (`native/`), a web shell (`web/`).
- Everything that decides what the city looks like works in 64-bit floats with the same order of random draws as the original, so that both can be
  compared number by number (`tools/numbers.mjs`), not just by eye.
- Shaders are written by hand in WGSL. Browsers without WebGPU get the original page.

## Blocked

Nothing.
