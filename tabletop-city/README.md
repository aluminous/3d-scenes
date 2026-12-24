# Tabletop city

A generated city seen from the air through a tilt-shift lens, so that it looks like a model on a table. There are six places: a river city, a harbour, hills, islands, ringed canals and a mountain valley. Each comes as a white and blue paper model or with realistic materials, by day, at golden hour and at night. Up close there are people, crossings, signals and traffic that keeps to the rules.

It runs on WebGL 2 with three.js 0.170.0, which the page loads from jsDelivr. It also loads a typeface, Jost from Google Fonts, and does without if that fails.

## Build

`sh build.sh` joins the files in `src/` into `index.html`, one page that opens as it is. It needs Python 3. That page is build output, so it is not kept here.

## What is where

The number at the front of a file gives its place in the page. All files share one scope.

- `page.html` controls and styles. `places.webp` the pictures in the place picker: renders of the page itself, so make them again when a place changes.
- `00` to `12` maths, polygons, the geometry builder, shorelines and noise.
- `20` and `21` the river city: its street grid, ground and blocks. `22` and `23` buildings, landmarks, parks, bridges and railways for all places.
- `24` the general city builder for any shoreline and relief, `25` the six places, `26` open ground, `27` to `29c` what only some places have, from the harbour to the mountains.
- `30` to `32` materials painted by the graphics card at the start, the sky, and the surface shaders. Every surface works out both looks.
- `40` and `41` trees, trains, boats and water.
- `42` to `44` the streets as a network of lanes and junctions, the traffic, the vehicles.
- `45` to `48` where people walk, the people, street furniture, and leaves for trees seen up close.
- `50` occlusion, reflections and the lens. `60` light, camera, controls and the loop.

## Good to know

- Metres, x east, y up, z south.
- A place and a number always give the same city: `index.html#harbour-42`. Every place opens with number 7, and the views were tuned on that one. Random numbers are drawn in a fixed order, so one call to the generator's `rng` more or less changes every city. For anything new, use `makeRng(seed + n)` or `hash2`.
- Relief exists twice: smooth ground for the realistic look and stacked card for the paper one (`26-land.js`). Check changes to roads and ground in both.
- For tests, set `globalThis.TABLETOP = { still: true, place: 'hills', seed: 42, mode: 1, light: 'night' }` before the page's script runs. The page then stands still, and `globalThis.tabletop.frame(time, step)` draws a frame. `maps`, `msaa`, `trees` and the other settings at the top of `start()` can be set the same way.
- No building copies a real landmark. The dense river city is the one to compare before and after a change.
- Tests so far ran in Chromium without a graphics card. Its speed on a real one and on phones has not been measured, and it has not been tested in Safari or Firefox.
