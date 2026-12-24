# Rust and WebGPU port: progress

Goal: one Rust core that draws the forest on any wgpu device, first in the browser, later as an Android live wallpaper and on macOS. The picture must match the three.js original in the folder above, then the speed, then the port should make use of what WebGPU adds.

## Done
- World, trees and props from a seed. Ten seeds give the same forest as the original, bit for bit.
- Camera, tour, light, weather and time.
- All drawing: plants, ground, scatter, sky, screen passes, falling things.
- `shot`: draws views without a window.
- Same picture, at commit 40a4454: 14 of the 16 reference views differ from the original by 0.1 to 0.7 out of 255 on average (structural similarity 0.983 to 0.999), drawn by the same software GPU. The two in falling snow differ by 1.0 and 1.8 (0.991 and 0.962), because the flakes no longer tremble. After that commit the picture was improved on purpose, see below.
- Faster: on that software GPU a frame takes 0.6 to 0.7 times as long as the original's, natively and in the browser. Everything that was added to the picture since then cost about 5 % of it. Real graphics cards were not at hand.
- Optimised with what WebGPU adds: compute shaders choose the distant trees, grass and litter, and the GPU draws what they found; shapes are drawn first, and light is worked out only for what shows of them; trees are drawn in pieces, each with its own level of detail; the far shadow map is spread over several frames.
- Sharper pictures from fewer pixels: the scene may have fewer pixels than the picture, which fills up over several frames as each looks at slightly other places (`taa.wgsl`). A machine that cannot keep up draws a smaller scene, and the picture keeps its size. Similarity to a picture drawn four times as fine, for the scene at 100, 70 and 50 % of the width: 0.948, 0.935 and 0.900 standing still, 0.909, 0.888 and 0.861 walking. Scaling a small picture up gave 0.69 to 0.75.
- Three code reviews by fresh pairs of eyes: of the drawing, of everything else, and of what was added later. All clear-cut findings are fixed; the others are listed under "Held off".
- The core compiles for Android.
- Browser page: draws in Chromium with WebGPU, on wide and on phone screens. All of its controls were tried with the real engine.
- More detail than the original, listed below under "Choices made".
- On screens that can show light brighter than white, the page offers a switch for it (`develop.wgsl` with `HDR`). Such a screen was not at hand, so the range was only checked by its numbers.
- Inputs for a live wallpaper: `Engine::page` (which home screen is showing) and `Engine::tilt`. The picture is right without them.

## Next
- Try it on real graphics cards and phones, and on an HDR screen: speed, heat, and how it looks.
- Shell for the Android live wallpaper, then macOS.

## The wallpaper app
Compared with `wallpaper-app/INTERFACE.md` by reading; no adapter is written yet, so nothing of this is tested.
- Fits: wgpu 31; a core without browser code, threads or clocks of its own; it uses the device it is given; motion comes from `dt`, and the shaders' clock starts over every few hours; `page` and `tilt` are inputs. `new` maps to `Engine::new` and `Renderer::new`, `resize` to `Engine::resolution` and `set_tier`, `frame` to `Engine::update` and `Renderer::draw`.
- Still missing: the adapter, `wallpaper/scene.json` and `wallpaper/thumb.webp`.
- To solve: the 28 MB of assets are loaded by the shell and not carried inside the crate, and are large for a shared app (see the half-size textures under "Held off").
- To check: whether everything stays within `Limits::downlevel_defaults()`. So far it only ran with the default limits.

## Choices made
- The original stays in the folder above as the reference, and as the page for browsers without WebGPU. The port has no WebGL fallback.
- Pictures are stored bottom row first, as in OpenGL, so the shaders could be carried over one to one.
- WebGPU has no geometry shaders. Compute shaders that write lists of what to draw do the same job, and are faster on most hardware.
- Falling snow, rain and leaves are drawn without the tremble of half a pixel that anti-aliasing gives everything else. In the original they had it.
- On purpose better than the original:
  - Leaves close by are drawn in overlapping pieces, each with its own tint, and fade before they are seen edge-on. On the nearest twigs grow single leaves and blossoms, chosen by a compute shader.
  - Ferns in the shade and thickets of bilberries under the pines, scattered by compute shaders like the grass.
  - Shadows where small things touch the ground, found in the depth of the picture.
  - Grass in four bands of distance and more fallen leaves. Where a fine kind hands over to a coarse one, they trade places one by one, so that no bald ring is left.
  - Snow on boughs is lit from the open sky. Clusters of blossom are lit as round, and light bounces among pale leaves.
  - Mountains past the edge of the map with crests, gullies, a treeline and snowfields, shaped by shaders when a world is made, and crags where the map climbs to its rim. The CPU knows the gullies of the rim too (`World::height_at`), so that plants stand on them and the camera stays above them.
  - Boughs of spruce and fir end in needles, and not in a bare spike.
  - Reeds are grown blade by blade, with round cattails. They were pictures on cards.
  - The litter on the ground has the relief of its leaves from low down too. It used to break into ribs there.
  - Stumps on a slope follow it with their roots. The lower side of 94 of the 303 stumps hung in the air.
  - Thin snow lies in the hollows of the ground and has a crisp edge. Rock has cracks of two sizes, runs of water and lichen.
- On purpose not like the original: rain does not turn into snow while the camera flies over the redwoods; the camera stays at the height of its path in low shots; every visit has another tour and other weather.

## Held off
Not clear-cut: each costs something, or may never matter.
- Fewer corners for near broad leaves on the low tier: would save about 11 MB on phones, but then a phone could not switch to a better tier without growing all trees again.
- Leaf cards made in the vertex shader instead of stored: about 23 MB less, for more pipelines and more work per vertex.
- `shader-f16` on phones: often faster there, but could not be measured, and nearly every shader would need care.
- A second set of textures at half size for phones: they download 28 MB and use a quarter of it. More files to look after.
- Growing the trees on several threads: half the time (0.3 s to 0.15 s), but only outside the browser.
- Raising the tier by itself on a fast phone: it would have to measure how soon the GPU is done, which costs power.
- When a second shell comes, the steps of loading, the rule for freezing rain and the names of the camera modes should move from `web` into `forest`.
- On phones held sideways the stick covers the button for the lens.
