# What the scenes share

Each scene is its own program with its own renderer. This folder holds the few pieces that were the same in all of them.

| Folder | What it is | Who uses it |
|---|---|---|
| `web/wasm.sh` | Compiles a crate to WebAssembly, runs wasm-bindgen and wasm-opt. The options are at its top. | every scene's `build.sh` for the web page |
| `headless/` | A graphics device without a window, a canvas, reading it back, PNG files. [How to draw every scene with it](headless/README.md), also without a graphics card | every scene's tool for pictures and timing |
| `canvas/` | A web page's canvas with a graphics device behind it, and what the browser reports about it | the pages of archipelago, brutalist-city, cube-of-sea, poolrooms, tabletop-city, unfinished-city and windy-hill; six-forests for a part of it |
| `timer/` | How long each pass of a frame takes on the graphics card | the cores of brutalist-city, poolrooms, rolling-dunes, tabletop-city and windy-hill, and their tools |

The crates are no workspace of their own: a scene names them by path, and they are built with the scene's versions, as its
`Cargo.lock` has them. So after a change here, build the scenes that use it.

- `headless` asks for wgpu 31 with Vulkan and Metal. A tool keeps its own name for things (`open`, `canvas`, `save`) in a small file
  that says what its scene wants of the device: which features, which limits.
- `canvas` is for browsers only and is empty elsewhere. The other pages open their canvas themselves: six forests for its bright
  colours, the shipping yard and the tropical seaside for larger limits, the rolling dunes until they are moved over.
- `timer` has no platform code, so a core may use it. Six forests and the tropical seaside measure time in other ways and keep
  their own.
- `web/wasm.sh` gives wasm-opt one list of features for all scenes: what every browser with WebGPU has. It needs a recent
  wasm-opt (the web site is built with binaryen 133); an old one stops at an option it does not know.

The web site builds a scene again when `canvas/`, `timer/` or `web/` changes and the scene uses it, see `.github/pages/pages.py`. `headless/` is in
no page. What hands do is shared, too, in `../controls`.
