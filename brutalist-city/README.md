# Endless brutalist city

An endless avenue through a city of brutalist concrete, green and full of life: towers, pods and bridges, halls under skylights, gardens, canals, traffic and people. Fly along it or stroll on the pavement, at any hour and in seven kinds of weather.

WebGL 2, no libraries and no image files: everything is worked out by the page itself. The only thing it loads is a typeface, Archivo from Google Fonts, and it does without if that fails.

## Run

Serve this folder over HTTP, for example with `python3 -m http.server`, and open it. There is no build. It is made of modules, so it does not start when opened straight from the disk. `package.json` only tells Node that the files in `js/` are modules.

## What is where

- `index.html` the page: loading, controls and styles.
- `js/main.js` the loop, the camera in the air and on foot, the controls and the places.
- The plan: `path.js` says what there is at every point of the avenue, how wide the pavement is, where people cross and where buses stop. `env.js` gives sun, moon and weather for every hour.
- What is built: `city.js` streets, buildings, gardens and canals in stretches of 64 m, `hall.js` the halls, `builder.js` the modelling kit for both. `worker.js` builds them away from the main thread.
- What stands about: `props.js` trees, plants and furniture, `cars.js` everything on wheels, `kit.js` tools for modelling small things.
- People: `body.js` their shapes, `gait.js` how they walk, stand and sit, `people.js` who is about and what they carry.
- `life.js` everything that moves: traffic, buses and their stops, cyclists, people on foot.
- Drawing: `renderer.js` the frame, `shaders.js` sky, light, fog and finishing passes, `materials.js` every surface of the city, `propshade.js` and `folkshade.js` things and people, `bake.js` the textures, painted at the start.
- `audio.js` the sound, made up as it plays.

## Good to know

- It is always the same city: what is built depends only on the distance along the avenue. Traffic and people near the camera are a small simulation, kept up only around the view.
- Metres, y up, z forward along the avenue, x to the left. Everything is drawn relative to the camera, so numbers stay small however far one goes.
- Noise on surfaces lives in world space and repeats after 3072 m. Every cell size has to divide that, or a seam shows.
- Every kind of weather in `env.js` has to give every number.
- For checks and for comparing pictures: with `globalThis.__test = { on: true }` set before the page loads, nothing moves by itself. `__city.st` holds place, hour and speed, and `__city.setWeather('rain', true)` changes the weather at once. `__city.stream(9)` asks for what is missing around the camera and returns 1 once all of it is there. `__city.tick(seconds)` moves on and draws one frame. `__test.free = { cam, fwd, up }` puts the camera anywhere.

So far it has been checked only in Chromium on Linux with software drawing, not on a graphics card.
