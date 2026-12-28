# Progress

A cube of sea with a yacht in it, ported from WebGL to Rust and WebGPU (wgpu), for the web and for an Android live
wallpaper from the same core. Everything on the list for this scene is done but a try on a real phone.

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
- All shaders and passes. The pictures match in all four cubes (table below).
- Web page on the Rust core, tested with mouse, touch, keyboard, phone motion, change of cube, loss of the graphics device,
  reduced motion, and with the WebGL original where there is no WebGPU.
- Wallpaper: runs through its own calls in all four cubes, also with odd sizes, sensors that give nonsense, changes of cube and
  quality, and for minutes on end. The water runs to whichever side the phone is tipped, and shaking throws it up. The yacht
  and the animals take another course after every start.
- In the app and in the window on a Mac, the wallpaper can be controlled as on the page (`core/src/wallpaper/visitor.rs`): one
  finger stirs the water, lifts the yacht, or turns the block from its sides and from beside it; two fingers turn and zoom
  from anywhere. W A S D or the left stick drive the yacht, the left and right arrows or the right stick turn the view, E and
  Q raise and lower it, and while it is paused every finger turns. The view stays as it was turned. The page has the same keys.
- The buttons on the page are those that all scenes have, made from `wallpaper/scene.json` by `../controls/web`, with the two pads
  for tilting and steering among them. The original keeps its own: a browser without WebGPU goes on to it, in `dist/webgl/`.
- Page and wallpaper keep up with a slow or hot device: while pictures come late, the water is worked out for fewer pixels,
  step by step, and for more again once there is time. On battery saver the wallpaper does the same.
- Bug check of the original by two reviewers. The fixes are in both versions.
- Code review of the port by fresh reviewers: simulation, drawing and page, and later twice more what had come since.

### What WebGPU gives it

- Water and ground are worked out once per pixel instead of once per sample, in a pass of their own. The outlines keep four
  samples a pixel. If need be, that pass works at a lower resolution than the outlines.
- The waves are added up in compute shaders, four texels at a time: a third of the time.
- Colour and distance of the things in the water are halved in one pass instead of two: eight passes fewer.
- Pictures that only one pass needs (those with four samples a pixel, and most depths) stay on the chip of phones and Macs and
  take up no memory: at medium quality about 170 MB less on the web page and 110 MB in the wallpaper (worked out, not
  measured).
- The pictures of the things in the water, which the water looks up, only cover the part around the block. On an upright
  screen that is about half: half the memory, and an eighth to a third off the time it takes to draw them.
- Not only for WebGPU: animals and ice lose the triangles that make no difference to the picture, corners take 24 bytes
  instead of 44, and back sides of closed shapes are left out.
- New in the port: a shoal of 768 to 2304 small fish in the deep. A compute shader moves them in the buffer that they are drawn
  from. They part around the whale, the dolphins and a finger.
- Two flaws of the original are gone: black specks on small animals, and the row of dots along the rim of the water.

### Pictures and speed, port against original

20 pictures: 5 views of each cube, among them rough sea, low quality and a phone. Difference in steps of 256, dither noise
included. Time to draw one frame in software, both on the same SwiftShader (the environment's fast build), 4 cores: the best of
two or three rounds, each the median of 5. High is 1280x800, low is 390x844.

| cube | mean difference | pixels more than 40 off | high: port, original | low: port, original |
|---|---|---|---|---|
| sand | 0.61 to 1.61 | 0.06 to 0.37% | 894, 2003 ms | 198, 425 ms |
| reef | 1.10 to 1.62 | 0.30 to 0.51% | 1885, 4627 ms | 428, 1174 ms |
| deep | 0.62 to 0.73 | 0.05 to 0.10% | 1143, 3592 ms | 313, 853 ms |
| ice | 0.70 to 0.89 | 0.10 to 0.13% | 1338, 3572 ms | 349, 1004 ms |

- Without the shoal, which the original does not have. It makes a frame in the deep 10 to 25 % longer.
- The largest differences are in the finest threads of light under water. There the original is the less exact one: its sums of
  waves use the sines of the graphics chip. With exact sines in a copy of it, the difference in the close view of the sand
  goes from 1.61 to 0.87, and in the view from above from 1.48 to 0.80.
- Chromium draws WebGL and WebGPU with two different software drivers here, so times of the two pages in a browser do not
  compare. On a real device they do: open the page with `#speed` at the end of its address.

## Next

1. A real phone: motion, speed and power can't be judged here. The page with `#speed` shows both versions side by side.
2. The app in the Android emulator once more: it last ran there with commit e5e17b3. What came since was tried through the
   app's own calls, but only on a computer.
3. Ideas: light that follows the time of day, HDR displays.

## Choices

- No engine or framework beyond wgpu and glam. The core works in f64 and hands f32 to the graphics chip.
- Shaders are written for WebGPU only. Where a browser lacks it, the web page shows the WebGL original.
- No local variables of a struct type in the shaders: wgpu gives every struct a memory layout, and strict Vulkan drivers
  turn down such variables. No arrays in workgroup memory either: SwiftShader loses the device over them.
- Four samples a pixel at every quality. The original takes two at low quality, but WebGPU knows only one or four.
- The glow of the original is weaker than meant whenever drops are in the air (it forgets to switch its blending back).
  The port shows it as meant.

## Held off, with reasons

- 120 pictures a second on a 120 Hz screen (web page): half would do and save power, one line in `tick` of `web/js/main.js`.
- Going without the runtime checks in shaders: 1.7 % faster, but needs `unsafe`, and only works natively.
- Leaving out the 60 % of the reef that lie deep down, in the view through the surface: one more pair of pipelines, and no
  gain that shows here.
- The things in the water are drawn with `discard`, which may keep some phone chips from skipping hidden ones early. Only a
  real phone can tell whether that matters.
- If a phone is late for another reason than the water, the wallpaper keeps its softest water for nothing. The web page notices
  that. The wallpaper should learn it only if a real phone shows the need.
- Now and then the whale knocks the yacht over for a second or two, in both versions.
