# Rust and WebGPU port: progress

Goal: one Rust core that draws the forest on any wgpu device, first in the browser, later as an Android live wallpaper and on macOS. The picture had to match the three.js original first, then the speed, then the port should make use of what WebGPU adds.

## Done
- World, trees and props from a seed. Ten seeds give the same forest as the original, bit for bit.
- Camera, tour, light, weather and time.
- All drawing: plants, ground, scatter, sky, screen passes, falling things.
- `shot`: draws views without a window.
- Same picture, at commit 40a4454: 14 of the 16 reference views differ from the original by 0.1 to 0.7 out of 255 on average (structural similarity 0.983 to 0.999), drawn by the same software GPU. The two in falling snow differ by 1.0 and 1.8 (0.991 and 0.962), because the flakes no longer tremble. After that commit the picture was improved on purpose, see below.
- Faster: on that software GPU a frame takes 0.6 to 0.7 times as long as the original's, natively and in the browser. Everything that was added to the picture since then cost about 5 % of it. Real graphics cards were not at hand.
- Optimised with what WebGPU adds: compute shaders choose the distant trees, grass and litter, and the GPU draws what they found; shapes are drawn first, and light is worked out only for what shows of them; trees are drawn in pieces, each with its own level of detail; the far shadow map is spread over several frames.
- Sharper pictures from fewer pixels: the scene may have fewer pixels than the picture, which fills up over several frames as each looks at slightly other places (`taa.wgsl`). Whoever shows the forest sets `Engine::share`: a smaller share makes a smaller scene, and a picture that is smaller too, but only by its square root. The page measures its own speed for that (`pace.rs` in `crates/web`), the wallpaper is told by the app. Similarity to a picture drawn four times as fine, for the scene at 100, 70 and 50 % of the width: 0.948, 0.935 and 0.900 standing still, 0.909, 0.888 and 0.861 walking. Scaling a small picture up gave 0.69 to 0.75.
- With a share below 1 the last steps get cheaper as well: lens blur, film and merging cost the same for each pixel of the picture, and the near shadow map is redrawn every other frame at every quality. The last picture is stretched to the new size, so a change does not start with grain. Glow and light meter keep the size they have at a share of 1, or the nights would get darker. On a Mac (Apple M5, 2560 x 1600, high detail) a frame at a share of 0.42 takes about 11 ms instead of 16, and at 0.58 it takes 14 instead of 18. The numbers for similarity are from before this.
- Smaller copies of textures are made a layer at a time while the forest loads, and the GPU is waited for after each. All at once they held 1 GB for a moment on a Mac, where the app now needs 1.6 GB at most instead of 2.5.
- Three code reviews by fresh pairs of eyes: of the drawing, of everything else, and of what was added later. All clear-cut findings are fixed; the others are listed under "Held off".
- `six-forests` (`crates/wallpaper`): the forest as a live wallpaper, with all assets inside. It is in the shared app, see below.
- Browser page: draws in Chromium with WebGPU, on wide and on phone screens. All of its controls were tried with the real engine.
- More detail than the original, listed below under "Choices made".
- On screens that can show light brighter than white, the page offers a switch for it (`develop.wgsl` with `HDR`). Such a screen was not at hand, so the range was only checked by its numbers.
- Inputs for a live wallpaper: `Engine::page` (which home screen is showing) and `Engine::tilt`. The picture is right without them.

## Controls on the page
The buttons are those that all scenes have, made from `wallpaper/scene.json` by `controls/web`; the map with the seed, the sound and the switch for bright light are the page's own (`crates/web/page/controls.js`). What they do is in `Panel` for `Forest`, in `crates/web/src/shell.rs`.

W A S D or the up and down arrows walk, left and right arrows look, E and Q rise and sink (E takes off, and coming down to dry ground lands), Shift hurries. Space holds everything still, P runs or stops the time of day, 1 to 6 visit a forest, T starts the tour, C goes from tour to walking to flying, M switches the sound, F fills the screen and H hides the controls. On a touch screen a push in the lower left walks. A click or tap on the picture puts the controls aside; once they are, it focuses the lens on what is there. The picture follows the hand that drags it; the original turned the other way from side to side.

## Next
- Try it on real graphics cards and phones, and on an HDR screen: speed, heat, and how it looks.
- macOS.

## The wallpaper app
In `wallpaper-app/`, through `crates/wallpaper` here and a small adapter there.
- Settings: which forest, the view (another each time the wallpaper comes into sight, always the same, or the filmed tour), the weather, and which of five lands. `hour`, `page` and `tilt` are followed.
- In the app itself, not on a home screen, one walks and flies through it as on the page (`crates/forest/src/visitor.rs`, with the `Moves` of `controls/`): walk, look, rise, hurry, zoom, and a tap to focus until one walks on. The first of these ends the tour or takes over the still view, without leaving the place; above the trees or the lake one flies. Coming back later finds the visitor where they stood. Another forest or view in the settings brings the tour back.
- It keeps to the app's limits (`Limits::downlevel_defaults()` with the phone's largest picture size) and raises none.
- A change of quality makes it again, as shadow maps and textures are made for one quality. The app says how much to draw (`Wallpaper::scale`), be it for a slow phone or because something lies over the wallpaper: that takes pixels from the scene and fewer from the picture, and moves nothing. The detail stays. With a share of the window's own resolution (`native`) the limits of the quality do not count, and the picture grows with the scene where that needs more pixels.
- Its pictures have 512 texels a cell at every quality, as phones have on the page. `tools/wallpaper-assets.py` makes them from `assets/`: 5.2 MB with the models instead of 28. In two views at medium detail the picture differs from one with the large files by 0.2 and 0.3 out of 255 on average.
- Its library in the app has 9.6 MB. Unpacking pictures, growing the land and the trees take under three seconds of one processor core here; the graphics chip adds its part.
- Textures are compressed on the graphics chip, but not where a software renderer stands in for one: the Android emulator only imitates that format, and stopped when the scene opened.
- Drawn through the app's calls on a computer: all six forests, day and night, rain and snow, the three qualities, another land, other settings while it runs, hiding and coming back, and odd window sizes. In an Android 14 emulator its card, its page and the scene itself show. Loading took twelve minutes there: that emulator works out decimal numbers in software.
- Not tried: setting it as wallpaper in Android, and any real phone.
- Another land grows between two frames: about a second on this computer.
- To draw it with a build of SwiftShader that checks shaders strictly, naga 31 needs a patch: it writes array strides for private variables, and that check refuses them.

## Choices made
- WebGPU only. The original was the reference until December 2026, and is now only in the history.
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
- The small textures of the wallpaper on the page for phones too: they download 28 MB and use a quarter of it. The page would need its own decoder for them.
- Growing the trees on several threads: half the time (0.3 s to 0.15 s), but only outside the browser.
- Raising the tier by itself on a fast phone: it would have to measure how soon the GPU is done, which costs power.
- On phones held sideways the stick covers the button for the lens.
