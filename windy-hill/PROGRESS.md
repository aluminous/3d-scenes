# Port to Rust and WebGPU

The original page, in JavaScript and WebGL 2, was the reference: "the page" below. Since December 2026 it is only in the history. The port is a Rust core on wgpu (`core/`) without any browser code. Thin shells carry it: a web page (`web/`), an Android live wallpaper (through `../wallpaper-app/INTERFACE.md`), and a program that takes pictures and times without a window (`native/`).

**Where it stands:** the port is finished. It looks like the page, draws a frame 2.8 to 7 times as fast on the same software driver, and has some things that the page does not have. It runs in the app on a phone with an Adreno 830 (28.7 ms a frame at medium detail, see `../wallpaper-app/PROGRESS.md`), but whoever worked on it had only software drivers.

**On that phone, tall grass and small flowers were missing** from 26 to 28 December 2026. Only `sow_grass` and `sow_flower` had `wind_felt` in them, with a loop of 16 steps that read a texture; slabs and turf are sown the same way without it, and were there. So the driver most likely refused both, and the app went on with shaders that do nothing. Played on a computer (`REFUSE='sow_grass!'`, see `../wallpaper-app/adapter/driver.rs`), the picture is the same as the phone's. Now the steps are written out, and grass does without them. **Not yet seen on the phone.** If something is still missing, the app's message names the shader: each kind that grows, and `bend`, now begins in a function of its own name. What phone drivers get wrong, from all scenes: `../wallpaper-app/SCENES.md`.

**Next:** a look at the grass on that phone, one on a graphics card, then the choices under "Held back".

**Left undone** when work was suspended on 24 December, 22:15 UTC. The islands and the clean edges of the rocks came last, so with them in:

- the check in motion, frame by frame, has not been repeated along the cliffs;
- the long run was cut off after one hour of use, without an error until then;
- five of the 33 pictures have not been compared again (three on foot, two from the air);
- speed, loading and graphics memory have not been measured again. Carving the rocks takes about 0.3 seconds longer without a browser.

## Picture

A tool took the same moment with the page and with the port, on the same software driver (SwiftShader), without what only the port has. Mean difference of a color, of 255:

| | right after the port | now |
|---|---|---|
| the nine places | 0.01 to 0.14 | 0.56 to 1.15, the two cliffs 3.66 and 3.54 |
| 20 other pictures: hours, layers, upright, zoomed, storm, on foot | 0.00 to 0.12 | 0.02 to 1.87, the storm at the cliff 3.19 |
| 4 pictures from the air | 0.00 to 0.12 | 3.00 to 6.45, and 30.5 on one flight that takes another way now |

What grew since then, and why:

- Rocks come in more levels of detail, so small triangles and the thin ink lines on them lie elsewhere. Side by side the pictures look the same.
- Fireflies and dust fly elsewhere, because they no longer jump at nightfall.
- Some things are painted better than on the page:
  - The islands off the headland have cliffs, turf, thickets and a lighthouse. On the page they are dark smudges.
  - The cliff south of the hill shows its rock. On the page it is green nearly all over.
  - Flowers sway: they lean when a gust comes and swing back, about three quarters of a swing a second. On the page they follow every
    tremble of the wind at once, about 10 changes of direction a second, and some snap round their stem when they lean past a
    certain angle. Blades of grass within 3 m of the eye have a calmer wind, too, but no swing. So flowers stand elsewhere than on the page. The numbers above are from before this.
  - Slabs of rock end in clean edges. On the page some end in a row of saw teeth when seen from close by, because the corners of the mesh miss the bent joints. On the coarser mesh for phones a few teeth are left.
  - The stern of the rowing boat follows its hull. On the page it is a flat brown board.
  - The brush marks on the last hills lie across the slope instead of standing upright like curtains.
  - The stems of far poppies are no longer dotted, and far hedges and shrubs are no longer cut off at the edge of their picture.
- Flights between places take another way: the page flew through the hill, the port flies over it.

## Speed

One frame at 960 × 540 in the browser, both on the same software driver:

| Place | page | port | times as fast |
|---|---|---|---|
| Stone path | 11.8 s | 2.9 s | 4.1 |
| Sea slope | 10.7 s | 2.9 s | 3.7 |
| Old oak | 10.8 s | 3.1 s | 3.5 |
| Gull cliff | 19.7 s | 2.8 s | 7.0 |
| Poppies | 8.5 s | 2.1 s | 4.0 |
| The swing | 8.4 s | 3.0 s | 2.8 |
| With the gulls | 20.6 s | 3.0 s | 7.0 |
| Standing stones | 11.8 s | 2.9 s | 4.0 |
| Mirror tarn | 8.8 s | 3.0 s | 2.9 |

Loading takes longer: 14 to 15 seconds there, against 9 for the page. All programs are made and all rocks are carved before the first picture. The page has nothing to download but itself; the port has a program of 1.4 MB, 0.35 MB when the server packs it, which it asks for at once.

Software drivers make heavy pixels and small triangles look dearer than a graphics card does. So these figures say how much less work the port does, not how fast it will be.

As a wallpaper it takes 150 MB of graphics memory at low quality, 210 MB at medium and 345 MB at high, on a page of 1080 × 2400 pixels.

## What WebGPU is used for

- **Grass, flowers, weeds and paving** are worked out once per frame by compute shaders, which also leave out what is not in sight, and drawn indirectly. The page worked out every blade anew for each of its corners, seen or not.
- **Rocks** are carved on the graphics card while loading, at several levels. A compute shader picks patches of 64 triangles each frame: those in sight, facing the eye, and as fine as their size asks for. Each level slides into the next coarser one before it gives way, so nothing jumps.
- **A rock's pixel is painted once:** a thin first pass notes which triangle is seen, then the costly shading runs for that one.
- **Shadow maps** leave out what cannot throw a shadow into the picture. The far one is drawn every third frame.
- **Leaves** are drawn from the nearest crown to the farthest, so hidden ones cost little.
- What is only needed while drawing never leaves the graphics chip where the driver allows that.

WebGPU has no geometry shaders. Compute shaders with indirect draws do that work here.

## What the page does not have

- Real grass on the open meadow, out to where the fields begin. The page only painted it. It costs less than 3 % of a frame.
- By itself: mist over water and low ground from dusk to morning, starlings that gather at dusk, a lighthouse whose lamp goes round by night, spray where waves meet the cliff, light that fireflies throw on grass and water, a light of its own for dawn, and a round trip that goes from place to place.
- By hand: grass and water part under a finger, a flick sends a gust, and gusts whirl up petals.
- On foot anywhere, E takes off for a free flight over the hill, up to 130 m high and 460 m from its middle.
- The panel says how many frames a second the page draws and how long each one takes.
- As a wallpaper: the view follows the home screen and the tilt of the phone, and a swipe sends a gust. Without those inputs it looks right too. On the app's own page and in the Mac window it is controlled as on the web.
- As a wallpaper it leaves to the app how much to draw (`scale`): fewer pixels all over and fewer, wider blades of grass, while ink, glow, specks and flowers keep their measure. The web page still looks after its own speed (`hold` in `web/page.js`).

## Repaired on the way

- In page and port: leaves were sorted with a random comparison, so their order depended on the browser.
- Only in the port: flights went through the hill, dust jumped at nightfall and at the edge of its swarm, brown slivers lay in the sea off the cliffs. Pieces of rock were drawn in an order that could change from frame to frame, which can flicker on a graphics card where two of them lie in one plane; now the order is fixed.
- In what is new: spray flew by an uneven clock, a resting mouse whirled up petals, dust came and went at once at two hours, and the light of fireflies ended at straight edges.
- Four reviews by a fresh reader each, the last one of the islands. What was clear-cut is repaired, the rest is listed below.

## Checked

- 117 sets of numbers of the world against the page's: the same but for rounding.
- In motion, frame by frame, at all places and on the flights: nothing pops or flickers (before the last change to the rocks).
- Three long runs with touches, flights, gusts, other sizes and settings: 7 hours of busy use, 35 hours of quiet use, and 2.6 busy hours with the version before the islands. No error, and memory stays level.
- The same moment gives the same picture in every run, to the last bit (11 pictures, three runs each), and in the browser the same as without one (five pictures; in one of them 48 of 518,400 pixels differ a little).
- `wallpaper check`: odd sizes, hours and settings, within the limits that the app asks for, and that a change of resolution between two frames leaves everything after it the same to the last bit. The app's own crate for this scene builds with this core and draws through the app's calls, which fit this scene as they are.
- The controls of the web page, a browser without WebGPU, and a graphics driver that stops.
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
9. **The first picture could come sooner** if what it does not need were made after it: the tarn's mirror (15 programs), and the clouds behind the visitor. Against: the first second could stutter.

## Choices made

- WebGPU only. Browsers without it get a plain message.
- Rocks are carved when the scene loads, not stored. At high quality they would be up to 58 MB to download; carving takes about two seconds on a software driver.
- Pictures are kept with the bottom row first, as in WebGL, until the last pass. That kept the shaders comparable with the original's.
- The wind's sound belongs to the web page, not to the core.
- The wallpaper turns the view a little at some places when the screen is upright, because they were framed for a wide page. The web page shows them as the original did.
- `extras` switches off what the original does not have; low quality on the phone does so.
