# Progress

A cube of sea with a yacht in it. The WebGL original is being ported to Rust and WebGPU (wgpu), for the web and for an
Android live wallpaper from the same core. The original stays here as the reference.

- `index.html`, `style.css`, `js/`: the WebGL original. Serve the folder over HTTP to run it.
- `core/`: the port. Simulation and drawing, without any platform code.
- `tools/`: checks of the port against the original: numbers (`numbers.mjs`, `compare.py`) and pictures (`pictures.mjs`,
  `compare-pictures.py`). `core/examples/` has the other half of each.

## Done

- Simulation of water, yacht, spray and block: same numbers as the original.
- Camera and picking.
- All shaders and passes. In the sandy cube the pictures match: on average 0.6 steps of 256 apart, most of which is dither
  noise. What is left is on edges, whose samples lie mirrored in WebGPU.

## Under way

- Creatures and plants of the other three cubes (reef, deep sea, ice): `reef.rs`, `deep.rs` and `ice.rs` are stand-ins.
- Bug check of the original.

## Next

1. Pictures of the other three cubes.
2. Web page on the Rust core, with every control of the original.
3. Speed against the original, measured in software.
4. Wallpaper files (see `../wallpaper-app/INTERFACE.md`).
5. Code review, then optimisation with what WebGPU offers, then water that moves with the phone.

## Choices

- No engine or framework beyond wgpu and glam. The core works in f64 and hands f32 to the graphics chip.
- Shaders are written for WebGPU only. Where a browser lacks it, the web page will offer the WebGL original.
- The glow of the original is weaker than meant whenever drops are in the air (it forgets to switch its blending back).
  The port shows it as meant.
