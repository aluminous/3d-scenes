# Poolrooms

An endless maze of tiled halls, canals and still pools, sunlit here and dark there, with nobody in it. Light that has passed the water draws nets on floors, walls and ceilings. One can walk and swim through it and slide down to other levels, or leave it to itself: then somebody strolls through it, or it shows one picture after the other.

A core in Rust draws it with WebGPU (wgpu). There are no image files and no models: the maze is planned, built and lit while one walks. Thin shells carry the core: a web page, a live wallpaper (`../wallpaper-app/`), and programs that take pictures without a window.

Where it stands, what has been checked and what has not: `PROGRESS.md`.

## Build

Rust 1.97, and for the web page the target `wasm32-unknown-unknown`, `wasm-bindgen` 0.2.130 and `wasm-opt`.

- `web/build.sh OUT` makes the web page: static files, to be served over http. `node tools/page.mjs OUT` then clicks through all of it in Chromium and says what does not do what it should; without a graphics card that takes a few minutes.
- `cargo run --profile quick -p native -- OUT a:kind=Rotunda b:kind=Shallow,n=2,mood=Sun` writes `OUT/a.png` and `OUT/b.png`: the best view of the first rotunda that is found, and of the third shallow pool in the sun. `native/src/main.rs` lists all keys; `frames=10` also measures how long each pass takes, and tells how much memory is in use.
- `cargo run --profile quick -p native --bin film -- OUT show=stroll seconds=300 keep=10` lets it play and keeps some of its pictures. `walk`, `look`, `touch` and `down` stand in for a hand.
- `cargo run --profile quick -p native --bin wallpaper -- check` runs the calls that the wallpaper app makes, with odd sizes, settings and hands. With `OUT.png` instead of `check` it takes a picture as a phone would show it.
- `cargo run --profile quick -p native --bin rays` sends the same rays through the maze on the graphics card and on the processor. Where they end at different places, light would come through walls.
- `cargo test --profile quick` checks what is easily broken unseen: that one can get everywhere, and through every opening without having to swim; that no wall has a gap one can look through; that no ring of tiles is cut by a wall or a ceiling; that no place stops the program; that strollers never get stuck; that toys stay rare, in rooms and in pictures, stay on the water, and never stick in anything; that lamps shine out of walls, ladders and loungers stand on a floor, and lifebuoys hang on a wall; that Rust and the shaders agree on the data they share. `RAYS=1200000 BLOCKS=12 cargo test --profile quick -p poolrooms --test holes` looks for gaps with many more rays, and `BLOCKS=102487 BUILT=2000 cargo test --profile quick -p poolrooms --test blocks` goes through every place that the slideshow can show.

## Controls

The same on the page and in the app; behind the icons of a home screen it only plays, and a finger leaves rings on the water. `../controls/` says what hands do in every scene.

- W A S D, up and down arrows, or the left thumb: walk. Shift hurries. In deep water one swims, and climbs out wherever one gets to an edge and goes on.
- Drag, or left and right arrows: look. Wheel or two fingers: zoom.
- Click or tap a place twice: one goes there, around the water if there is a way.
- Go into the mouth of a slide and one slides down to the next level.
- 1 to 9: the halls. 0: another place. Space: everything stands still, though one can still look and walk. On the page also T: stroll, or walk by oneself; H: hide the controls; F: full screen.

A stroll ends when somebody walks, and goes on when it is picked again.

## How it works

**The maze** goes on forever, and every place in it is always the same: chance is drawn from the seed of a level and the place itself. It is planned in blocks of 38 m. Each has a landmark, one of nine kinds of large halls, and never the same as the block next to it. Streets lead to it from the four sides, bands of coloured tiles run along their walls, and canals go through whole rows of blocks. Rooms fill what is left, joined one to the next into long chains, so that whoever leaves a street gets deeper and deeper; a few loops lead back. Streets and halls are light, and it gets darker the farther one goes from them. But some rooms at the very end are bright again, or have a slide that leads down, and about one room in 30 has something in it, such as a rubber duck. All rooms are designed by hand, and take the size and the openings that the plan gives them.

**Tiles** are 15 cm wide, and everything is a whole number of them long, wide and high: rooms, doors, steps, pools, and the way around a column or a slide. So joints meet at every edge and go on around every corner. Only beside the ring of tiles around a round opening are tiles cut, as a tiler would cut them. No picture of tiles is laid on anything; the shader works out joints, rounded edges and small differences from the number of each tile: its shade, how it lies a little askew, and the slow wave in its glaze, which bends what is mirrored there.

**Light** is worked out once for every piece of the maze, 9.6 m wide, on the graphics card and while one walks. First it spreads through the air from place to place, so that it goes around corners. Then rays measure it on every surface. What comes there by way of the water is kept apart, together with where it has passed the surface: this part shimmers. Only the sun is drawn anew in every frame. One comes to a level by a slide, and a ride takes as long as the light at its end needs.

**Nets of light.** A wave is a lens. So a sheet of light, cut into small triangles, is laid on the water, each corner moves to where the waves send the light there, and a triangle is as bright as it has become smaller. That is done for eight distances from the water. Floors under water, and walls and ceilings that the water throws light at, all take their nets from these, where their light has passed the water.

**Water** is one surface at height 0 everywhere. It shows what is under it, bent and with the red taken out of it, and what stands above it upside down, more of that the flatter one looks.

## What is where

`core/` has no browser code, no window and no clock of its own. What each file is for stands at its top.

- The maze: `maze/plan.rs` its plan, `maze/choose.rs` what the rooms are and what light they have, `maze/build.rs` builds it, `rooms/` all rooms, doors and slides, and what is to be found in them, `site.rs` what they are built with, `chance.rs`.
- Tiles: `tiles.rs` the measure of everything, `solid.rs` what is solid and what is air, `faces.rs` and `sheet.rs` the sheets of tiles that cover it, flat and bent, `mesh.rs` their corners, `finish.rs` colours and formats.
- Light: `bake.rs` works it out, `lists.rs` the maze as rays see it, `near.rs` keeps 8 x 8 pieces of the maze around whoever looks, `shade.rs` the shadows of the sun.
- Water: `waves.rs` waves and nets, `rings.rs` rings on it.
- What lies around: `things.rs`, `shapes.rs`.
- Who is there: `walk.rs` walks and swims, `path.rs` finds the way, `wander.rs` strolls, `picks.rs` chooses pictures, `ride.rs` and `track.rs` slides, `stage.rs` what is shown.
- How it is drawn: `scene.rs` one frame, `post.rs` its last steps, `gpu.rs` helpers over wgpu, `shaders.rs` joins the pieces in `shaders/`.
- `wallpaper.rs` the scene as a live wallpaper: the calls of `../wallpaper-app/INTERFACE.md`.

`web/` is the page round it, `native/` the programs above, `wallpaper/` what the app needs to know about the scene; the page takes its controls from there, too.

For tests, `window.__OPT = {manual: true}` before the page's script lets it stand still, and hands over `window.__pool` and `window.__step(seconds, seen)`.

## Good to know

- Doors, windows and slides are always in the middle of a cell, 16 tiles wide, and columns stand on the lines between cells. So no room has to know where its doors are to keep them free. `rooms/mod.rs` explains it.
- `x` and `z` lie flat, `y` points up, and lengths are in tiles unless a name says otherwise.
- Rays know the maze only tile by tile. What is round is a pile of tiles to them, so light is measured a little in front of it, and it mirrors only what is farther away.
- Rays are followed in Rust and in WGSL (`walk::march` and `trace` in `world.wgsl`), and both must find the same. `rays` compares them.
- Numbers that shaders need as well are written once, in Rust. `shaders.rs` lists them, and every shader gets all of them.
- Browsers check WGSL more strictly than wgpu does. After a change to a shader, open the page once: all programs are made while loading, so one look finds every mistake.
- What phone drivers get wrong stands in `../wallpaper-app/SCENES.md`. Because of it no more than two loops are inside each other in the light's shaders, and none reads a texture there.
