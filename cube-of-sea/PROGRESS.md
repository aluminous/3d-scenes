# Progress

A cube of sea with a yacht in it. The WebGL original is being ported to Rust and WebGPU (wgpu), for the web and for an
Android live wallpaper from the same core. The original stays here as the reference.

- `index.html`, `style.css`, `js/`: the WebGL original. Serve the folder over HTTP to run it.
- `core/`: the port. Simulation and drawing, without any platform code.
- `web/`: the web page around the core. `build.sh` makes `web/dist`.
- `tools/`: checks of the port against the original: numbers (`numbers.mjs`, `compare.py`) and pictures (`pictures.mjs`,
  `compare-pictures.py`). `core/examples/` has the other half of each.

## Done

- Simulation of water, yacht, spray and block, and all creatures and plants of the four cubes: same numbers as the
  original. In the deep and the ice the two part after some hundred frames, when rounding tips one decision of an animal or a
  floe the other way.
- All shaders and passes. In the sandy cube the pictures match: on average 0.6 steps of 256 apart, most of which is dither
  noise. What is left is on edges, whose samples lie mirrored in WebGPU.
- Web page on the Rust core, tested with mouse, touch, keyboard, phone motion, change of cube, loss of the graphics device,
  reduced motion, and with the WebGL original where there is no WebGPU.
- Bug check of the original by two reviewers. The fixes are in the port, and go into the original here next.

## Under way

- Comparison of the pictures of the other three cubes.

## Next

1. Speed against the original, measured in software.
2. Wallpaper files (see `../wallpaper-app/INTERFACE.md`), with water that moves with the phone.
3. Code review, then optimisation with what WebGPU offers.

## Choices

- No engine or framework beyond wgpu and glam. The core works in f64 and hands f32 to the graphics chip.
- Shaders are written for WebGPU only. Where a browser lacks it, the web page will offer the WebGL original.
- The glow of the original is weaker than meant whenever drops are in the air (it forgets to switch its blending back).
  The port shows it as meant.
