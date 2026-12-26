# Rolling dunes: where it stands

Everything in `PLAN.md` is built: the land, the light, sand at every distance, blown sand, all eight places, night, the wallpaper calls and the web page, where one can fly about with a finger or two. **The page has run on one Android phone,** in the browser. How fast it is there is not known. The wallpaper has never been on a phone. Everything under "Checked" comes from software drivers (Mesa's llvmpipe, and SwiftShader in Chromium), so it says nothing about speed, warmth or battery.

**Next:** the speed on a phone. The page writes it under "Controls", and the wallpaper app has a benchmark.

## Checked

| What | Result |
|---|---|
| Sand neither made nor lost while the dunes grow | 1.0000 of it kept in both sand seas. The finer squares have open edges and keep 0.9993 to 1.0016 |
| No sand steeper than it can lie (`cargo test`) | At most 0.2 % of any square lies steeper than 35.5°, away from rocks |
| Never black | No black pixel at 8 places and 16 hours each, in 480 small pictures through a day with jumps of the clock (`check days`), and in full wind at 540 × 1200, also 6 cm above the sand. Mean brightness never under 49 of 255 |
| The page in Chromium | All shaders load. One finger, two fingers, pinch, mouse, wheel and keys do what they should, and the clock goes to midnight. If the graphics device is taken away, the page asks for another one and goes on. If something breaks, it says so and offers to start again |
| The wallpaper calls (`check odd`) | 16 odd inputs and 6 odd sizes one after another, no complaint from the driver |
| The library for the wallpaper app, built for a computer | Draws through `wallpaper-app/tools/pictures.py`, at dusk and at midnight. Not yet built for Android |
| Flicker, by turning the view by a third of a pixel at a time | Next to none: at most 51 of 328,000 pixels change much |
| The ground while one moves over it | No visible jump when a square is exchanged for a finer one, on three paths compared step by step |
| New shadows when the sun moves, in Chromium | 7 to 17 ms of processor time a frame while the day passes, 15 to 30 while the hour is dragged. Before, it took 18 to 27 and 45 to 87 |

On llvmpipe, 540 × 1200, "The great dune" takes about 0.4 s a frame and "Grains" 0.8 to 0.9 s, nearly all of it for the ground. That is about as long as when the ground was made once for each place.

## Known flaws

- From high above, blown sand looks like a frayed edge on the crest.
- The edge of a shadow that falls on a far slope has small steps.
- Grains out of focus look sprinkled if one looks at single pixels.
- The sky has not been compared in numbers with `study/sky.py`, only by eye with the photos.

## Not done

- **Furrows.** A finger drew them once, and they did not look like furrows in sand, so they are switched off. `marks.rs` and the shader still have them: `touch=` in `native` shows one.
- **Rocks to stand beside**, and the view from the rocks (photo 10). Rocks are good for far and halfway so far.
- Sand that slides is drawn, not simulated.

## Learned

- **Two things made the picture black for good.** A panic in Rust: the page stays, but nothing draws any more. It came when the clock jumped while the shadows of the hour before were half done. And single pixels far below zero: with several samples a pixel, a thin streak is also worked out for points outside it, and the glare spreads one bad pixel over half the picture. So what goes into the glare has to be clamped, and the page has to say when it stops.
- **A finer square of land needs its wind from the land around it.** With its edges cut off, the wind took them for cliffs and left a frame of low ridges in the sand. Nobody saw it before one could fly.
- **Hard ground must lie far below.** The wind digs every hollow down to it, and then the floor shows.
- **Slides need far more time than one thinks.** With a few rounds after each step the great dunes ended with slopes of 45°. Going from the highest point to the lowest moves sand to the foot in one go, and long slopes are first settled on a grid four times as wide.
- The time step of the simulation has to grow with the square of the cell, or dunes hardly grow.
- Even sand and regular seasons give even ridges. Patchy sand, wandering winds and rocks make them look real.
- A crest that runs askew over a 4 m grid shows as a row of steps against the sky. It is smoothed a little while loading.
- Shadows are found by the processor, row by row as the light goes. Keeping them in those rows, without turning them back, and packing them into 16 bits without a branch made that two to seven times faster, and the pictures stayed the same to the last bit.
- What stands behind the skyline need not be drawn. While the viewer rests, a few squares in every frame are checked for that and then left out.
