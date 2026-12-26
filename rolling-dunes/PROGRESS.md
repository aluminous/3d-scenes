# Rolling dunes: where it stands

Everything in `PLAN.md` is built: the land, the light, sand at every distance, blown sand, all eight places, night, the wallpaper calls and the web page, where one can fly about with a finger or two. **The page has run on one Android phone,** in the browser: there "Grains", the slowest place, holds 60 frames a second at 822 × 1676. That is 58 % of the pixels its screen has there. The wallpaper runs in an Android 14 emulator, but has never been on a phone. Everything under "Checked" comes from software drivers (Mesa's llvmpipe, and SwiftShader in Chromium), so it says nothing about speed, warmth or battery.

**Next:** does that phone also manage all the pixels it has? The page tries by itself now, and writes under "Controls" how far it got. And how fast is the wallpaper there? The app has a benchmark.

## Checked

| What | Result |
|---|---|
| Sand neither made nor lost while the dunes grow | 1.0000 of it kept in both sand seas. The finer squares have open edges and keep 0.9993 to 1.0016 |
| No sand steeper than it can lie (`cargo test`) | At most 0.2 % of any square lies steeper than 35.5°, away from rocks |
| Never black | No black pixel at 8 places and 16 hours each, in 480 small pictures through a day with jumps of the clock (`check days`), and in full wind at 540 × 1200, also 6 cm above the sand. Mean brightness never under 53 of 255 |
| The page in Chromium | All shaders load. One finger, two fingers, pinch, mouse, wheel and keys do what they should, and the clock goes to midnight. If the graphics device is taken away, the page asks for another one and goes on. If something breaks, it says so and offers to start again |
| How sharp the page draws | With pretended screens and speeds it finds the right size: all the pixels of the screen for a quick phone after 10 seconds, fewer for a slow one, and it takes them back at a place that is too heavy |
| The wallpaper calls (`check odd`) | 16 odd inputs and 6 odd sizes one after another, no complaint from the driver |
| The library for the wallpaper app, built for a computer | Draws through `wallpaper-app/tools/pictures.py`, at dusk and at midnight. A frame takes 0.3 ms of processor time, and about 3 in the first 20 frames at a place |
| The wallpaper in an Android 14 emulator, as an app with this scene alone (a copy of `wallpaper-app/android/build.py` with one folder and a name of its own, `app.scenes.dunes`) | Works, in one go and without a crash: the picker, the scene's page and its settings, Android's preview and its gear, home and lock screen, sleeping and waking, tilting, turning the screen, leaving twice while it loads, the speed display, and the first turn of the benchmark. Seen: "The great dune", "Sun over the erg" and "Grains". Behind another app and with the screen off it takes no processor time |
| The same app built for phones (`arm64-v8a`), 7 MB | Signed, aligned for pages of 16 KB, and it needs only Android's own libraries. Not run yet |
| Flicker, by turning the view by a quarter of a pixel at a time | From afar next to none: at most 0.011 % of the pixels blink, at five places. At "Grains" 0.35 %, at 6 and 12 cm above the sand 0.05 to 0.1 %. With round grains and flashes at random it was 2.9 % and 4 to 10 %. At 60 cm, where there were no glints before, 0.36 % |
| The ground while one moves over it | No visible jump when a square is exchanged for a finer one, on three paths compared step by step |
| New shadows when the sun moves, in Chromium | 7 to 17 ms of processor time a frame while the day passes, 15 to 30 while the hour is dragged. Before, it took 18 to 27 and 45 to 87 |

On llvmpipe, 540 × 1200, "The great dune" takes about 0.32 s a frame and "Grains" 0.9 s, most of it for the ground. At 824 × 1700 "Grains" takes 1.4 s, where it took 1.7 with round grains, and the ripple field 0.7 instead of 1.0.

## Known flaws

- The edge of a shadow that falls on a far slope has small steps.
- Grains that lie on the ground never move by themselves. Only what flies does.
- The sky has not been compared in numbers with `study/sky.py`, only by eye with the photos.
- In the emulator the screen is black between the loading color and the first picture. There the first picture takes seconds, and it seems to be shown before it is drawn. A phone should wait for it: worth watching.

## Not done

- **Furrows.** A finger drew them once, and they did not look like furrows in sand, so they are switched off. `marks.rs` and the shader still have them: `touch=` in `native` shows one.
- **Rocks to stand beside**, and the view from the rocks (photo 10). Rocks are good for far and halfway so far.
- Sand that slides is drawn, not simulated.

## Learned

- **Glints blink for three reasons**, and each needs its own cure. Where a picture of grains is made smooth between two of them, their faces are mixed, and some mixture always throws the sun at us: a row of dots along every edge. Seen flat, a face is thinner than a pixel, and is hit or missed. And a very bright dot gets a hard edge, however softly it fades: limit how bright it is first, then let it fade.
- Grains that a photo would show out of focus need no faces, only their glints. That looks better, and is faster.
- Glare has to be made from the picture that is already out of focus. Made from the sharp one, every soft disc has a bright dot in its middle.
- **What looks like a flaw of the ground can be the sand in the air.** Far crests had teeth against the sky. They were ribbons of blown sand, each level, and on a crest that climbs they stood like stairs. Without wind the teeth were gone, which was quicker to see than any reason thought up before. Now each ribbon lies along its crest, and noise finer than a pixel is left out of it.
- **Two things made the picture black for good.** A panic in Rust: the page stays, but nothing draws any more. It came when the clock jumped while the shadows of the hour before were half done. And single pixels far below zero: with several samples a pixel, a thin streak is also worked out for points outside it, and the glare spreads one bad pixel over half the picture. So what goes into the glare has to be clamped, and the page has to say when it stops.
- **A finer square of land needs its wind from the land around it.** With its edges cut off, the wind took them for cliffs and left a frame of low ridges in the sand. Nobody saw it before one could fly.
- **Hard ground must lie far below.** The wind digs every hollow down to it, and then the floor shows.
- **Slides need far more time than one thinks.** With a few rounds after each step the great dunes ended with slopes of 45°. Going from the highest point to the lowest moves sand to the foot in one go, and long slopes are first settled on a grid four times as wide.
- The time step of the simulation has to grow with the square of the cell, or dunes hardly grow.
- Even sand and regular seasons give even ridges. Patchy sand, wandering winds and rocks make them look real.
- A crest that runs askew over a 4 m grid shows as a row of steps against the sky. It is smoothed a little while loading.
- Shadows are found by the processor, row by row as the light goes. Keeping them in those rows, without turning them back, and packing them into 16 bits without a branch made that two to seven times faster, and the pictures stayed the same to the last bit.
- What stands behind the skyline need not be drawn. While the viewer rests, a few squares in every frame are checked for that and then left out.
