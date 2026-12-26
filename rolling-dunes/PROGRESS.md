# Rolling dunes: where it stands

Everything in `PLAN.md` is built: the land, the light, sand at every distance, blown sand, all eight places, night, touch, the wallpaper calls and the web page. **It has never run on a real graphics card or phone,** only on software drivers (Mesa's llvmpipe, and SwiftShader in Chromium). So nothing is known about speed, warmth or battery.

**Next:** a look at it on a phone and on a graphics card. The page writes its speed under "Controls", and the wallpaper app has a benchmark.

## Checked

| What | Result |
|---|---|
| Sand neither made nor lost while the dunes grow | 1.0000 of it kept in the sand sea and on the pan. The finer squares have open edges and keep 0.998 to 1.022 |
| No sand steeper than it can lie (`cargo test`) | At most 0.2 % of any square lies steeper than 35.5°, away from rocks |
| The page in Chromium | All shaders load, sky drags turn the view, sand drags draw, places, hours and looks change |
| The wallpaper calls (`native`'s `check`) | 18 odd inputs and 6 odd sizes one after another, no complaint from the driver |
| The library for the wallpaper app, built for a computer | Draws through `wallpaper-app/tools/pictures.py`. Not yet built for Android |
| Flicker, by turning the view by a third of a pixel at a time | Next to none in six places (at most 17 of 594,000 pixels change much). A trace in the ripples of "Sun over the erg" (479). In "Grains" 6 % change, because the single grains themselves move |
| Coarser ground (`fine` 0.5 instead of 0.25) | At most 440 of 540,000 pixels look different, in five places, before the land was last grown again |

On llvmpipe, 540 × 1200, "The great dune" took 0.46 s a frame, nearly all of it for the ground: 100 to 170 patches of 2,300 triangles, four samples a pixel. A graphics card finds triangles far easier than that driver does, so this says nothing about a phone.

## Known flaws

- Smoke that blows straight toward the viewer looks like a frayed edge on the crest.
- Dark notches show at the foot of a plume just behind the brink, when the wind is strong.
- The edge of a shadow that falls on a far slope has small steps.
- The bare ground of the pan is plain from close by. The one place there looks from 80 m up.
- The sky has not been compared in numbers with `study/sky.py`, only by eye with the photos.

## Not done

- **Rocks to stand beside**, and the view from the rocks (photo 10). Rocks are good for far and halfway so far.
- Sand that slides is drawn, not simulated.

## Learned

- **Slides need far more time than one thinks.** With a few rounds after each step the great dunes ended with slopes of 45°. Going from the highest point to the lowest moves sand to the foot in one go, and long slopes are first settled on a grid four times as wide.
- The time step of the simulation has to grow with the square of the cell, or dunes hardly grow.
- Even sand and regular seasons give even ridges. Patchy sand, wandering winds and rocks make them look real.
- A crest that runs askew over a 4 m grid shows as a row of steps against the sky. It is smoothed a little while loading.
- What stands behind the skyline of the place is left out once and for all when the mesh is made. That took away up to half of the patches in view and changed no pixel in the ten pictures compared.
