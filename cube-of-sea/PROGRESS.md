# Progress

A cube of sea with a yacht in it, ported from WebGL to Rust and WebGPU (wgpu), for the web and for an Android live
wallpaper from the same core.

- `webgl/`: the WebGL original, which stays as the reference. Serve the folder over HTTP to run it.
- `core/`: the port. Simulation and drawing, without any platform code. `core/src/wallpaper.rs` is its face for a wallpaper,
  which `core/tests/` drives as a phone would (`cargo test --release`).
- `web/`: the web page around the core. `build.sh` makes `web/dist`, with the original in it for browsers without WebGPU.
- `wallpaper/`: what the app in `../wallpaper-app` needs to know about the scene.
- `tools/`: tests of both pages in a browser, and checks of the port against the original: numbers, pictures and speed. See
  its `README.md`. `core/examples/` has the port's half of the comparisons.

## Done

- Simulation of water, yacht, spray and block, and all creatures and plants of the four cubes: same numbers as the
  original. In the deep and the ice the two part after some hundred frames, when rounding tips one decision of an animal or a
  floe the other way.
- All shaders and passes. The pictures match in all four cubes (table below). What is left is on edges, whose samples lie
  mirrored in WebGPU.
- Web page on the Rust core, tested with mouse, touch, keyboard, phone motion, change of cube, loss of the graphics device,
  reduced motion, and with the WebGL original where there is no WebGPU.
- Wallpaper: runs through its own calls in all four cubes, also with odd sizes, sensors that give nonsense, changes of cube and
  quality, and for minutes on end. The water runs to whichever side the phone is tipped, and shaking throws it up.
- Bug check of the original by two reviewers. The fixes are in both versions.
- Speed measured in software against the original (table below).

### Pictures and speed, port against original

20 pictures: 5 views of each cube, among them rough sea, low quality and a phone. Difference in steps of 256, dither noise
included. Time to draw one frame in software, both on the same SwiftShader (the environment's fast build), 4 cores, median
of 5. High is 1280x800, low is 390x844.

| cube | mean difference | pixels more than 40 off | high: port, original | low: port, original |
|---|---|---|---|---|
| sand | 0.54 to 0.66 | 0.00 to 0.14% | 1840, 2405 ms | 258, 420 ms |
| reef | 0.85 to 1.19 | 0.12 to 0.73% | 4359, 4086 ms | 586, 969 ms |
| deep | 0.53 to 0.67 | 0.03 to 0.18% | 4069, 3597 ms | 490, 879 ms |
| ice | 0.60 to 0.75 | 0.04 to 0.26% | 3048, 3669 ms | 443, 943 ms |

At low quality the port takes one sample to a pixel where the original takes two, as WebGPU knows only one or four.
Chromium draws WebGL and WebGPU with two different software drivers here, so times of the two pages in a browser do not
compare.

## Next

1. Code review by someone fresh: under way.
2. Optimisation with what WebGPU offers. Done so far: the water and the ground are worked out once per pixel instead of once
   per sample, if need be at a lower resolution than the outlines, and the back sides of closed shapes are left out. The times
   above are from before that.
3. A real phone: motion, speed and power can't be judged here.

## Choices

- No engine or framework beyond wgpu and glam. The core works in f64 and hands f32 to the graphics chip.
- Shaders are written for WebGPU only. Where a browser lacks it, the web page shows the WebGL original.
- No local variables of a struct type in the shaders: wgpu gives every struct a memory layout, and strict Vulkan drivers
  turn down such variables.
- The glow of the original is weaker than meant whenever drops are in the air (it forgets to switch its blending back).
  The port shows it as meant.
