# Port to Rust and WebGPU

The page in `parts/` stays as the reference. The port is a Rust core on wgpu (`core/`) without any browser code. Thin shells carry it: a web page (`web/`), an Android live wallpaper (through `../wallpaper-app/INTERFACE.md`), and a program that takes pictures and times without a window (`native/`).

**Where it stands:** the port is finished. It looks like the page, draws a frame 2.6 to 7.5 times as fast on the same software driver, and has some things that the page does not have. **It has never run on a real graphics card or phone**, because there is none here.

**Next:** a look at it on a phone and on a graphics card, then the choices under "Held back".

## Picture

`tools/compare/compare.sh` takes the same moment with the page and with the port, on the same software driver (SwiftShader), without what only the port has. Mean difference of a color, of 255:

| | right after the port | now |
|---|---|---|
| the nine places | 0.01 to 0.14 | 0.48 to 1.10, the two cliffs 3.01 and 3.20 |
| 20 other pictures: hours, layers, upright, zoomed, storm, on foot | 0.00 to 0.12 | 0.02 to 1.69, the storm at the cliff 2.99 |
| 4 pictures from the air | 0.00 to 0.12 | 2.76 to 6.45, and 30.5 on one flight that takes another way now |

What grew since then, and why:

- Rocks come in more levels of detail, so small triangles and the thin ink lines on them lie elsewhere. Side by side the pictures look the same.
- Fireflies and dust fly elsewhere, because they no longer jump at nightfall.
- Two things are painted better than on the page: the brush marks on the last hills lie across the slope instead of standing upright like curtains, and the stems of far poppies are no longer dotted.
- Flights between places take another way: the page flew through the hill, the port flies over it.

## Speed

One frame at 960 × 540 in the browser, both on the same software driver:

| Place | page | port | times as fast |
|---|---|---|---|
| Stone path | 11.6 s | 2.7 s | 4.2 |
| Sea slope | 10.8 s | 2.9 s | 3.7 |
| Old oak | 11.5 s | 2.9 s | 3.9 |
| Gull cliff | 21.9 s | 2.9 s | 7.5 |
| Poppies | 9.6 s | 2.3 s | 4.2 |
| The swing | 8.6 s | 3.2 s | 2.7 |
| With the gulls | 21.2 s | 3.0 s | 7.1 |
| Standing stones | 12.1 s | 4.7 s | 2.6 |
| Mirror tarn | 9.7 s | 3.5 s | 2.7 |

Loading takes longer: 15 to 19 seconds there, against 9 to 12 for the page. All programs are made and all rocks are carved before the first picture.

Software drivers make heavy pixels and small triangles look dearer than a graphics card does. So these figures say how much less work the port does, not how fast it will be.

As a wallpaper it takes 150 MB of graphics memory at low quality, 210 MB at medium and 340 MB at high, on a page of 1080 × 2400 pixels.

## What WebGPU is used for

- **Grass, flowers, weeds and paving** are worked out once per frame by compute shaders, which also leave out what is not in sight, and drawn indirectly. The page worked out every blade anew for each of its corners, seen or not.
- **Rocks** are carved on the graphics card while loading, at several levels. A compute shader picks patches of 64 triangles each frame: those in sight, facing the eye, and as fine as their size asks for. Each level slides into the next coarser one before it gives way, so nothing jumps.
- **A rock's pixel is painted once:** a thin first pass notes which triangle is seen, then the costly shading runs for that one.
- **Shadow maps** leave out what cannot throw a shadow into the picture. The far one is drawn every third frame.
- **Leaves** are drawn from the nearest crown to the farthest, so hidden ones cost little.
- What is only needed while drawing never leaves the graphics chip where the driver allows that.

WebGPU has no geometry shaders. Compute shaders with indirect draws do that work here.

## What the page does not have

- By itself: mist over water and low ground from dusk to morning, starlings that gather at dusk, spray where waves meet the cliff, light that fireflies throw on grass and water, a light of its own for dawn, and a round trip that goes from place to place.
- By hand: grass and water part under a finger, a flick sends a gust, and gusts whirl up petals.
- As a wallpaper: the view follows the home screen and the tilt of the phone, and a swipe sends a gust. Without those inputs it looks right too.

## Repaired on the way

- In page and port: leaves were sorted with a random comparison, so their order depended on the browser.
- Only in the port: flights went through the hill, dust jumped at nightfall and at the edge of its swarm, brown slivers lay in the sea off the cliffs.
- In what is new: spray flew by an uneven clock, a resting mouse whirled up petals, dust came and went at once at two hours, and the light of fireflies ended at straight edges.
- Three reviews by a fresh reader each. What was clear-cut is repaired, the rest is listed below.

## Checked

- 117 sets of numbers of the world against the page's: the same but for rounding.
- In motion, frame by frame, at all places and on the flights: nothing pops or flickers.
- Two long runs in which days of use go by, with touches, flights, gusts, other sizes and settings: going on while this is written, no error and no growing memory so far.
- `wallpaper check`: odd sizes, hours and settings, within the limits that the app asks for. The app's own crate for this scene builds with this core and draws through the app's calls.
- `cargo clippy` without a warning, `cargo test`.

## Held back

Each of these is worth deciding with a phone in hand.

1. **Four samples to a pixel cost 16 bytes of depth each frame.** One sample at low quality would save that. For: less memory traffic, which drains a phone. Against: harder edges, on grass above all.
2. **The near shadow map is drawn anew every frame.** Every second or third frame would do for what stands still. Against: the shadows of leaves in the wind would stutter.
3. **The finest rocks take about 42 of 58 MB at high quality** and could be carved only near the place one is at. Against: carving again on every flight, and more code.
4. **What never moves is written anew into its buffer each frame.** Keeping it would save a little. Against: `scene.rs` would have to keep two kinds of lists.
5. **The simulation of parted grass keeps running** while a mouse rests on near grass, and once the visitor has walked. Two small compute passes a frame, on the web page only.
6. **Low quality never shows mist but still makes its program** and a grid of 3.5 MB. Against: it would have to be made when the quality changes.
7. **Loading on several threads** took 2.2 instead of 2.8 seconds here (programs, textures and the world at the same time, about 30 lines). Against: the app asks for scenes without threads of their own. These would end before `new` returns, so an exception could be worth it if loading feels slow on a phone.
8. Two taps within 0.17 seconds at different places draw a stroke between them. Rare.

## Choices made

- WebGPU only. Browsers without it get a plain message; the original page still runs there.
- Rocks are carved when the scene loads, not stored. At high quality they would be up to 58 MB to download; carving takes about two seconds on a software driver.
- Pictures are kept with the bottom row first, as in WebGL, until the last pass. That keeps the shaders comparable with the original's.
- The wind's sound belongs to the web page, not to the core.
- The wallpaper turns the view a little at some places when the screen is upright, because they were framed for a wide page. The web page shows them as the original does.
- `extras` switches off what the original does not have; low quality on the phone does so.
