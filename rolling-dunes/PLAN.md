# Rolling dunes: plan

A sea of sand from the great dune on the horizon down to single grains, in clean air or dust, by day and by moonlight. A Rust core on wgpu, a web page and a live wallpaper, like the scenes next door.

Three things were tried out before writing this, because the scene fails if they do: whether a short simulation grows believable dunes, what color measured dust gives the sky, and whether sand holds up at arm's length without any grains as geometry. The scripts and pictures are in `study/`. They run on the processor and are throwaway.

**The scene is built now.** Where it departs from this plan, the text says so in a line that begins with *As built*. What has been checked and what has not: `PROGRESS.md`.

![Four test pictures: wide, blowing sand, ripples, grains](study/four-shots.jpg)

*Shape, light and sky come from the simulations below. Not finished work: the sand in the air (top right) lies on the slope like fur, and the pale line on the crests is a fault of the test renderer.*

## 1. The idea in five sentences

1. **Dunes, ripples and grains are three separate problems**, each simulated or drawn at its own size, and handed over by how much ground a pixel covers.
2. **The dunes are grown by a wind simulation while building the scene, not on the phone.** Real dunes move meters a year, so on screen they stand still.
3. **What moves is what moves in life:** streamers over the ground, smoke off the crests, small avalanches, creeping ripples, dust in the air. All of it follows one wind.
4. **The sky is computed from measured desert dust**, and the same dust lights the sand, hazes the distance and glows in the plumes.
5. **Nearly everything stands still between two frames**, so shadows, sky and light are worked out rarely, and a frame is little more than ground, blown sand and film look.

## 2. What the study found

### Dunes: one simulation makes all the types

![Four kinds of dune from one simulation](study/dune-types.jpg)

*From above, each 512 m across. One wind with much sand: transverse. One wind with little: barchans, some joined. Two winds in turn: linear. Three winds in turn: a star-dune network.*

Only the wind and the amount of sand differ. The model, per step:

1. Wind stress over the relief: a Fourier transform that speeds the wind up toward the crest (Jackson and Hunt; as in the dune model of Kroy, Sauermann and Herrmann).
2. An air pocket behind each brink, bounded by a line falling 14°, where no sand moves.
3. Sand flux that needs some meters to reach its full load, picks up where the wind speeds up and drops where it slows.
4. Avalanches wherever a slope passes 34°, until it is back near 32°.

Learned on the way, to carry into the port:

- **Sand must also creep sideways down a slope.** Without it, the field falls apart into streaks along the wind.
- **Creep has a stability limit:** time step × creep × flux / cell² has to stay below about 0.2, or slopes get a checkerboard.
- **Avalanches need many rounds at the end.** Eight a step left slopes of 45°; 250 at the end brought all four fields to 33 to 35°.
- **The wind should sway a little.** A perfectly steady one leaves small steps near the crests; one that swings by 30 to 40° to either side gives clean, S-shaped crests.
- 2000 steps at 256² took about a minute on one processor core. That is why it runs when building, not when loading.
- A finished landscape of 1024² compresses to 350 to 500 KB, one of 512² to 130 to 200 KB.

### Sky: dust alone is beige, not peach

The size and absorption of dust come from sun photometers in Saudi Arabia (Dubovik 2002, Solar Village, 1998 to 2000). Mie scattering from those sizes gives back the measured share of light scattered instead of absorbed: 0.915 at 450 nm and 0.951 at 630 nm, where the measured values are 0.92 at 440 and 0.96 at 670.

What dust does, compared with clean air:

- **The blue goes.** Dust scatters all colors about alike, so the sky turns white, then beige.
- **It eats blue and green.** The iron oxide in it absorbs below about 560 nm. A smooth curve instead of that edge gives a yellow sky; the edge brings it toward peach. It fits all four photos tried (1, 2, 3 and 6) better, though only a little.
- **A white glow sits round the sun.** Large grains throw light forward, blue in the narrowest cone. So the glow is neutral near the sun and warmer further out.
- **The horizon darkens and browns** when the load is heavy, and a low sun fades out before it sets.

Two consequences for the look:

- **The photos are also warm because of the camera.** Their skies fit best with a white balance of 7500 to 8500 K. So the peach is part physics, part film look, and the scene needs both.
- **Thick dust and crisp shadows exclude each other at a low sun.** The table shows direct sunlight against skylight, on a surface facing the sun. Shadows are crisp above about 2 and gone below 0.5.

| Dust (optical depth) | Sun at 3° | 5° | 8° | 12° | 20° | 40° |
|---|---|---|---|---|---|---|
| 0.05 | 2.6 | 4.5 | 6.1 | 6.2 | 7.0 | 7.8 |
| 0.1 | 1.2 | 2.5 | 3.8 | 4.0 | 4.6 | 5.4 |
| 0.2 | 0.3 | 0.9 | 1.8 | 2.1 | 2.6 | 3.3 |
| 0.3 | 0.1 | 0.4 | 1.0 | 1.3 | 1.8 | 2.3 |
| 0.5 | 0 | 0.1 | 0.3 | 0.6 | 1.0 | 1.4 |
| 0.8 | 0 | 0 | 0.1 | 0.2 | 0.5 | 0.8 |

The skies in the photos fit a depth of 0.35 to 1.6, but their shadows need less than 0.2. No single setting gives both. **Rule:** the default dust gets thinner as the sun sinks, so that shadows stay, and the film look supplies the rest of the warmth. The "Dust" setting overrides it, up to a storm with no shadows at all.

*As built:* the sky and the haze take a thicker dust than the light of the sun does, so skies are peachy while shadows stay crisp. That is what the photos show, but no single real load of dust does it. In the true color look the difference is smaller.

### Sand up close: works without grains as geometry

The lower two test pictures use the same land. Ripples come from hopping and creeping grains (Nishimori and Ouchi 1993), which gives the forks and wandering lines for free. Single grains are two layers of round bumps placed by a hash in the shader. They blend into plain noise as a pixel grows larger than a grain. The handover works, but leaves a faint smooth band across the last picture, to be removed in milestone 3.

## 3. Sand at every distance

What decides is how much ground one pixel covers:

| A pixel covers | What is drawn | How |
|---|---|---|
| over 3 cm (wide shots) | Dune shape. Ripples only change how the slope shines | Ripple slopes stored as average and spread, so they turn into a direction-dependent roughness and never shimmer |
| 0.3 mm to 3 cm (standing) | Ripples as real relief with their own shadows | Height map from the ripple simulation, moved by the mesh nearby, by normals further off |
| | Grains as fine speckle | Noise whose contrast falls with the square root of the number of grains in the pixel, as an average of real grains would |
| | A rare glint | The number of mirror-like faces per pixel, by chance (Deliot and Belcour 2023). Sparse: sand is not glitter |
| under 0.3 mm (lying down) | Single grains, 0.2 to 0.3 mm | Hashed bumps, each with a color: amber quartz, clear quartz, a few dark minerals. Light shines through the clear ones |

*As built:* grains are not round. Each has twelve flat faces, on some worn down, and their edges are a little soft. A heap of them, poured by the processor, is drawn once from above and laid out over the ground. The shader looks into it as into a relief, and gives every grain its own color, tilt and polish, so that one does not see the heap again. A face is a mirror: where it throws the sun at the eye it flashes, so different grains light up as one moves. Farther away, where faces get smaller than a pixel, glints are scattered by chance, of about one grain in a hundred where the angle is best, most of them faint and a few brilliant. All in all they send as much light as the faces would, until it is more than film can hold.

*As built:* grains in the air are the same crystals, each traced through by itself: light is bent where it enters and leaves, and every face flashes as it comes round. Real ones start at about 50°, come down at about 14° and turn several hundred times a second (White and Schulz 1977), far too fast to see. The closer the eye is to the sand, the slower time goes for them, as in the films that show how sand moves.

**How sand takes light**, at all distances: a rough diffuse surface that stays bright at its edges, some light let through toward a low sun, and light bounced from slope to slope. The last makes hollows glow orange, and is most of what separates sand from clay.

## 4. What moves

One wind: a direction that sways, and gusts that cross the land. Stress over the relief comes baked with the landscape, for a few wind directions.

| | In nature | In the scene |
|---|---|---|
| Streamers | About 0.2 m wide and 1 m apart, whatever the wind (Baas and Sherman 2005), and often over 50 m long (Sherman 2013) | A layer in the ground shader that flows along the baked wind, only where the stress passes the threshold |
| Smoking crests | Sand shoots off the brink, over the air pocket, and rains onto the slip face | See below |
| Avalanches | Start at about 34°, stop at 32°; most often while the wind is rising (Pelletier 2015) | A small simulated patch on a slip face in view: a rolling and a resting layer. Tongues stay visible until the wind smooths them |
| Ripples | Height about 4 % of their spacing; spacing and speed grow with the wind above a threshold of 0.22 m/s shear velocity (Andreotti 2006) | The ripple simulation runs on a patch round the viewer in close places, every few frames |
| Dust | Rises with the wind and stays for hours | The dust load follows the wind slowly |
| Dunes | Meters a year | Still |

**Smoking crests are the hardest part of the look.** The test shows what not to do. The plan:

- The boundary of the air pocket, which the simulation already has, is the path of the plume. It leaves the brink level, falls slowly and spreads.
- The amount comes from the flux at the brink, in pulses with the gusts, and thins with distance. In the test it was the same everywhere, which looks like fur.
- It has to stand in the dune's shadow until it rises above the shadow line. The glowing edge against a dark slope in the photos is exactly that, and the test left it out.
- Drawn as a thin layer at half or quarter resolution, marched only between the ground and the top of the plume.

*As built:* not marched. Every piece of a crest sends out one ribbon along the path of the grains, at half resolution, with noise that flies along it. It costs little and stands in the dune's shadow as it should.

*As built:* avalanches are not simulated. They are drawn as tongues that run down the slope, spread and fade. Ripples creep along as a whole instead of being simulated.

## 5. Places

Composed for a tall screen first: a calm sky in the upper third for clock and icons, the subject below the middle.

| | Place | After | Shows |
|---|---|---|---|
| Wide | **The great dune** | photos 2, 5 | A star dune with a lit and a dark side, smaller dunes before it |
| Wide | **Sun over the erg** | photo 1 | Crest behind crest into the haze, the sun in the picture |
| Wide | **Smoking crests** | photos 8, 9 | Low sun behind blowing sand |
| Wide | **Barchans** | the drawing | Crescents on bare ground, from higher up |
| Middle | **Along the crest** | photo 3 | A sharp brink leading into the picture, ripples at the feet |
| Close | **Ripple field** | photos 4, 6 | Eye at knee height, ripples in the foreground |
| Close | **Slip face** | | Avalanches below a brink |
| Close | **Grains** | | A hand's breadth above the sand, shallow focus, grains hopping past |

Later, if wanted: **From the rocks** (photo 10). Dark sandstone, a blue sky and clouds are a scene's worth of work of their own. Small dark outcrops far off, as in photos 2 and 3, are cheap and are in.

*As built:* there is no bare ground anywhere. Hard ground lies 30 m below the hollows, so barchans have nothing to stand on, and their place is now **Crescent ridges**: rows of ridges whose crests wind and join, seen from 66 m up. Only rocks look out of the sand.

**Hours:** noon is pale and flat, so the clock lingers at a low sun. At night the moon is the same sun, far dimmer, in the same dust, with stars that dust swallows toward the horizon.

**On the wallpaper:** `page` and `tilt` move the view a little, so near sand slides against far dunes. A finger draws a furrow that the wind fills again, and sets off an avalanche on a slip face. Settings: place, wind, dust, look (photo or true color).

*As built:* the furrow does not look convincing and is switched off for now. On the web page fingers move the viewer instead: they turn the view, fly over the sand and come down to it.

## 6. How a frame is drawn

Within `Limits::downlevel_defaults()`, no optional features.

| Part | How often | Notes |
|---|---|---|
| Sky, light from the sky | When sun or dust have moved enough to see | Twelve wavelengths, not three, stored as colors. Affordable because it is rare |
| Shadows | Same | For every point the height of the horizon toward the sun, in one sweep over the land, by the processor, one square of land a frame. Gives soft edges, and serves ground and plumes alike |
| Ripples, avalanches | Every few frames, close places only | Compute |
| Ground | Every frame | Squares of 32 × 32 cells that get finer toward the viewer, chosen anew for every frame, four samples a pixel for the crests |
| Blown sand | Every frame, at half or quarter resolution | |
| Film look | Every frame | Exposure, white balance, curve, glow round the sun, grain against banding |

**Land:** the sand sea is 4 km at 4 m a cell and goes round, with squares of 1 km at 1 m and 256 m at 0.25 m where one stands. The pan, now a sand sea of ridges, is 2 km at 2 m with 512 m at 0.5 m. Each finer square is grown on from the wider one, which also tells it how the wind comes in.

**Traps already known:**

- Heights may not be stored in 16-bit floats: at 50 m they step by 3 cm. *As built:* they are in textures of 32-bit floats, where the vertex shader picks them up. Slopes are in a 16-bit one.
- Crests are the first thing one sees, and a 1 m grid makes them jagged. The mesh has to follow the brink line, which the simulation knows.
- Smooth dusty skies show bands in 8 bits, so the last pass needs noise.

**Goal on a phone:** 8 ms a frame at medium detail. That is a goal, not an estimate. For scale: the archipelago takes 19 to 21 ms on an Adreno 830, with clouds that this scene does not have.

**To reuse:** `tropical-seaside` has a Fourier transform and an atmosphere in WGSL, `windy-hill` and `cube-of-sea` have the wallpaper calls and the picture tools.

## 7. Order of work

Each step ends in pictures to look at. The riskiest come early.

1. **Land.** The simulation in Rust as a tool, two landscapes (star dunes with smaller ones on them, barchans on bare ground). *Done when all four types appear, no slope passes 35°, and no sand is lost or gained.*
2. **Light.** Sky, sun, shadows, haze, film look, on the plain ground. *Done when "The great dune" stands beside photo 2 without looking wrong, and the sky matches `study/sky.py`.*
3. **Sand at every distance.** *Done when one flight from 500 m to 5 cm shows no seam, no shimmer and no repetition.*
4. **Blowing sand.** *Done when "Smoking crests" stands beside photos 8 and 9. If the layer cannot get there or costs over 3 ms on a phone, the fallback is soft sprites sent along the same path.*
5. **Wallpaper.** The three calls, `scene.json`, the adapter, and a first run on a real phone. Early on purpose: speed decides what milestone 6 can afford.
6. **Life and places.** Avalanches, live ripples, touch, all eight places, night, small outcrops, the web page.

## 8. Decided

1. **The dunes stand still.** No time-lapse.
2. **Both looks,** the photo look by default and true color as a setting.
3. **Rocks far and halfway** for now. Rocks to stand beside, and the view from them (photo 10), later.

## 9. The study

Python 3 with numpy, numba, scipy and Pillow. In an empty folder, with the scripts copied in:

```sh
python3 sky.py             # dust from the measurements; writes dust1.npz and dust2.npz (twice the iron)
python3 crisp_shadows.py   # the table in section 2
python3 dune_types.py star 2000 && python3 dune_types.py wandering 2000   # also: transverse, barchan, two_winds
python3 ripples.py
python3 render.py          # the four pictures
```

Assumed, not measured: the color of the sand, the height of the dust layer (2.2 km), twice the iron of Solar Village, and which way and how wide the cameras of the photos looked. The sky fits rest on those, so read them as "about". The script that made the fits is not kept, because it needs the photos.

Photos are numbered in the order they were sent, the drawing of dune types being the seventh.

## Sources

- Dubovik and others 2002, [Variability of absorption and optical properties of key aerosol types](https://www.cfa.harvard.edu/hitran/HITRAN2012/Aerosols/papers/dubovik_et_al._(2002).pdf): size and absorption of dust, table 1
- Andreotti, Claudin, Pouliquen 2006, [Aeolian sand ripples](https://arxiv.org/abs/cond-mat/0506758)
- Kroy, Sauermann, Herrmann 2002, [Minimal model for sand dunes](https://arxiv.org/abs/cond-mat/0203040) (abstract only)
- Paris and others 2019, [Desertscape simulation](https://hal.archives-ouvertes.fr/hal-02273039v1) (abstract only), and Nilles and others 2024, [the same on a graphics card](https://www.scitepress.org/Papers/2024/123156/123156.pdf)
- Pelletier and others 2015, [Avalanches on slip faces](https://openaccess.city.ac.uk/id/eprint/12538/) (from a summary)
- Baas and Sherman 2005, [Formation and behavior of aeolian streamers](https://earthref.org/ERR/88093) (from a summary)
- Deliot and Belcour 2023, [Glints by counting](https://arxiv.org/abs/2306.05051)
- White and Schulz 1977, [How hopping grains fly and spin](https://www.cambridge.org/core/product/identifier/S0022112077002183/type/journal_article) (abstract only)
- Hillaire 2020, [Sky and atmosphere](https://diglib.eg.org/handle/10.1111/cgf14050) (abstract only)
