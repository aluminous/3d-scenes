# Rolling dunes

A live sea of sand: eleven places to start from, from the great dune on the horizon to a view from high rocks and to single grains a finger's breadth away, at any hour, with as much wind and dust as you like. From ten of them you can fly over the sand and come down to it; the other one is a flight without an end: high over the dunes, along a crest, through a gap between walls of rock, down to a single grain, each time in another light and after a while over other land. The dunes were grown by a wind simulation, and whoever wants another land can have a new one grown on their own graphics card. The sky is worked out from measured desert dust. The wind comes in gusts. It drives sand over the ground in streamers and carries it off the crests, and on the slip face sand really breaks loose and runs down: the graphics card works all of that out while you watch. The grains on the ground are one small heap, laid out again and again with other colors and another tilt. Only the few that hop past in the wind are drawn one by one. Their sizes and shapes are those that were measured in dunes, and on ripples the coarse ones lie on the crests. Sand that the wind keeps going is pale, and what has lain still in the hollows is red, as in pictures from above: the simulation carries the color along with the sand. Out of the sand looks what is left of a tableland of sandstone, as in Wadi Rum in Jordan or in the south of Algeria: walls 50 to 100 m high along its middle, then mesas, then single towers, and beyond them only sand. From near by the walls break up into blocks between their layers and joints, no two alike, down to the grain. Sand climbs up their feet, piles up in their corners and trails off behind the boulders.

A core in Rust draws it with WebGPU (wgpu). Thin shells carry the core: a web page, an Android live wallpaper (`../wallpaper-app/`), and a program that takes pictures without a window. There are no photos or models in it. The first land, the ripples and the dust are 3.7 MB of numbers that `grow/` and `blow` make.

Why it is built this way, and what the physics rest on: `PLAN.md`. What has been checked and what is open: `PROGRESS.md`.

## Moving about

Hands do the same as in every other scene, on the web page and on the scene's own page in the wallpaper app: `../controls/README.md` lists fingers, mouse, keys and game controllers. In the dunes this means:

- **Move:** walk over the sand, or fly: the higher you are, the faster. Near the ground you go up and down with it; from some 25 m up you stay at one height, and the dunes rise and fall below. Push in the lower left, or W A S D.
- **Up and down:** the two buttons at the right, or E and Q. You can come down to a finger's breadth above the sand.
- **Two fingers, or the right mouse button,** hold the ground and pull it along. Spread them, or turn the wheel, to come closer to what is there.
- **Two taps** on the sand take you most of the way there, two on the sky bring you back to where you stood at first. So does the button of the place you are at, on the web page.
- **Space** lets everything stand still. You can still look and walk around.

On the web page the buttons go to a place, and so do the keys 1 to 9 and 0 for the first ten. T starts the tour, F fills the screen, and H puts the controls aside and brings them back where they were. So does a tap on the picture, and the button that stays at the bottom. The controls are in five sections, which `wallpaper/scene.json` lists: Place, Weather, Terrain, Camera and Performance.

"Camera" lets the view move by itself: through one place, or on the web page also from one place to the next. Wide places are seen from an airplane, in several shots with a moment of dark between them: each goes straight on at one height, slowly near the ground and faster high up. Close to the sand it is one slow round trip that follows the ground. Whoever moves the view stops that, and goes on from there.

"Endless flight" goes on by itself. There you can only look around, and some seconds later you look ahead again; W and S, or the left thumb, set the pace. It is a row of flights of about a minute each, with a moment of dark between them. Some stay over the sand. Others show how one kind of land goes over into the next: from deep sand up to the foot of a wall, along it, through a gap, over the top, or out from stony ground into the dunes. No two in a row show the same kind of thing, such as grains or rocks, unless there is no other way, and the sun stands ahead, to one side or behind, in turn. Whoever does not want to wait taps twice, or presses "Endless flight" once more. After two flights the next one goes over other ground, if that is ready by then: it is made while one flies.

## Another land

"Generate another" on the web page makes a new land from a number and shows it from above while it grows. Then the view comes down to the place. `?land=5` in the address asks for land 5. "Back to the first" brings back the one that the scene starts with. Which dunes grow there, and how red they are, goes by the Rub' al Khali: long ridges most often, now and then stars, giant crescents or ridges across the wind. All places exist on every land. For most of them the scene looks for the spot that is most like the one on the first land. For the two at the rocks it tries many spots and judges what one would see from there. In the app the setting "Land" can change it each day or week; that happens in the background.

"Sand" tells how much of it there is. "Deep" hides the ground below, and is what the scene begins with; only before the tableland a stony plain looks out here and there. "Thin" and "Little" show grey, flat ground between the dunes, as near Liwa: about a fifth and two fifths of the ridges stand on it. The land is made for that, which takes as long as another land does. `?sand=1` or `2` in the address asks for it, and the app has the same setting.

On a home screen fingers belong to the launcher, so there the wallpaper moves only with the home screens and the tilt of the phone. The furrows that a finger once drew are switched off everywhere, because they did not look like furrows yet; `marks.rs` still has them, and `touch=` in `native` shows one.

## How many pixels it draws

"Resolution: Dynamic" draws as sharply as the device can at the frames a second that are asked for: fewer pixels when it gets slow, more when there is time again. Whoever wants the same share of the pixels all the time chooses that instead. This works alike on the page and in the app, where "Detail" also sets how many pixels there may be at most. On the page "Performance" shows how many it draws, and how fast. The page keeps these choices for the next visit. The scene itself does not measure how fast it is: the page does that, and in the app the app does, which also has fewer pixels drawn while something lies over the wallpaper.

GSR 2, a button on the page and a switch in the app, draws the land with fewer pixels and makes the picture out of several frames in a row, up to twice as wide and high as the land was drawn. It is off by default. At rest the picture is close to one drawn in full; while the view moves, edges may show small steps. The benchmark in the app can compare both.

## Build

Rust 1.97, and for the web page the target `wasm32-unknown-unknown`, `wasm-bindgen` 0.2.130 and a recent `wasm-opt` (npm's `binaryen` has it): see `../shared/web/wasm.sh`.

- `web/build.sh OUT` makes the web page: static files, to be served over http.
- `cargo run --release -p native -- OUT dusk:place=1,hour=18.2` writes `OUT/dusk.png`. `native/src/main.rs` lists all keys; `frames=10` also measures how long each pass takes, and `upscale=2` tries GSR 2. With `go=` you walk or fly off from a place, as visitors of the page do. With `at=`, `to=`, `pitch=` and others you can look from anywhere, to find new places. `seed=5` takes the picture on land 5, and `sand=1` or `2` on thinner sand. `flight=wall/3/0` flies along a wall in one of several ways and lights, and `flights=6,wait=1` takes pictures of the endless flight; without `wait=1` it stays over the first land, as nobody makes the next one.
- `cargo run --release -p grow -- erg OUT` grows the sand sea again; also `pan`, `ripples` and `light`. The sand sea takes about twelve minutes on four processor cores. Steps that are done are kept in `OUT` and not done again, so empty it after a change to the simulation. It also draws the land from above there.
- `cargo run --release -p native --bin blow -- again erg OLD.f32 OUT 200 …` lays the bedrock under a land that was grown like that, lets the wind of today go over it once more, and makes the finer squares. `blow erg 5 OUT` makes land 5 as the scene does it, and with `SAND=1` or `2` before it with less sand. `blow sights` has to be run after the first land or a place on it has changed: it writes down what the scene looks for on other lands. `blow lookouts` tells which places among the rocks would be found, `blow ways` draws ways for flights near a site, and `blow tops` how high all rocks reach. The head of `native/src/bin/blow.rs` tells the rest.
- `cargo run --release -p native --bin check` makes the calls of the wallpaper app with odd sizes, hours and settings, and goes through a day at every place to see that no picture is black. It also checks that the gusts vary as much as they did in a storm that was measured (`check gusts` does only that), that whoever chooses a place gets there even while its land is still being made (`check places`), that the view comes down to a new land evenly (only `check zoom` does that, for one land and one place, as in `check zoom 5 3`, and says how long that takes), that hands move the view and find back, that it draws as many pixels as it is told, without a jump of the view, that the first picture with GSR 2 is right, that sliding sand neither piles up without end nor vanishes, that sand between walls ends even, and that as much sand runs over the ground as is drawn. `check odd`, `check hands`, `check sharp`, `check days` and `check slides` do a part each.
- `cargo test -p rolling-dunes` checks the shaders, the light, the marks in the sand, that no sand lies steeper than it can, that it piles up in the corners of rocks, that the ground has no gaps and hides nothing that can be seen, the camera, that wide shots are flown straight on at one height, jumps of the clock, and the wallpaper's list of places.

## What is where

`grow/` runs only when the land is to change:

- `sim.rs` the wind, what sand it carries, how red that is, and how sand slides. `rocks.rs` what stood in the way of the wind that grew the first lands. `ripples.rs`, `dust.rs` how dust scatters light, `picture.rs` a land from above, `main.rs` which land is grown by which winds.

`core/` has no browser code, no window and no clock of its own:

- `places.rs` the eleven places. `scene.rs` one frame from start to end.
- `land.rs` heights, slopes, how red the sand is and where the ground looks out, and the sweeps that find shadows and still air. `shadows.rs` when to sweep again. `marks.rs` furrows.
- `ground.rs` chooses for every frame which squares of ground are drawn, how fine each is (coarser far away, and where the land is even), and what is in it: only sand, also what rocks near by do to it, or bare ground, too. The less there is, the less time it takes. `crests.rs` where sand blows off.
- `streamers.rs` sand that runs over the ground. `plume.rs` the air behind a crest, and what it carries off there. `slides.rs` sand that slides down a slip face.
- `bedrock.rs` what lies under the sand: the tableland, what is left of it, and where small rocks look out. `make.rs` new lands, from the giants to the finer squares, with the wind of `wind.rs`, which the graphics card works out; in it also stands which kinds of dunes there are, how often, and how high the ground lies. `terrain.rs` which land there is, and what is still to be made of it. `spots.rs` finds the places on it, and `lookouts.rs` the two among the rocks. `map.rs` shows it from above while it grows, and comes down to the place.
- `flights.rs` the endless flight: which flight comes next, and land for it that is made meanwhile. `sites.rs` finds where a flight is worth it, `track.rs` a way for it, `ridge.rs` those along the tableland, and `relief.rs` tells them how high its rocks reach. `charts.rs` all that has to be known about a square before it can be drawn. `speeds.rs` how much faster or slower the wind is there than on flat ground. `work.rs` cuts long work into pieces, so that no picture waits for it, and at the start shares it among the processors; `desk.rs` lets the processor and the graphics card take turns with it.
- `film.rs` how the camera moves by itself at a place: the shots from an airplane, and the round trips.
- `walls.rs` makes the walls, mesas and towers of the tableland, for an eye that is near or far, and `crags.rs` the blocks into which they break near by. `rocks.rs` breaks smaller rocks into their blocks. `drifts.rs` piles sand up beside all of them, and `piles.rs` settles for which of them that shows. `crowd.rs` knows which rocks stand round about, how fine each has to be, and which of them is made next; `ahead.rs` finds out what will be needed next, along a flight or where somebody steers, and when. `picture.rs` picks the triangles that can be seen, and `outcrops.rs` draws them, out of the large buffers of `pool.rs`. `cast.rs` what the lamp sees of them, for their shadows, and which parts of the land have nothing between themselves and the lamp.
- `camera.rs` what hands do to the view: it takes the `Moves` of `../controls`. `resolution.rs` how many pixels are drawn, for a share that the page or the app chooses. `lens.rs` what the eye sees from where it stands.
- `sky.rs`, `air.rs` and `moon.rs` sun, moon, sky and dust, in twelve wavelengths. `haze.rs` the air between the eye and the land, worked out once for each picture. `hops.rs` where the grains are that fly close by. `tile.rs` pours the small heap of grains.
- `upscale.rs` GSR 2: a large picture out of several small ones. On a Mac, Apple's MetalFX can do that in its place (`Effort::metalfx`, `../metalfx`).
- `wallpaper.rs` the scene as a live wallpaper: the calls of `../wallpaper-app/INTERFACE.md`.
- `shaders/`: `grain.wgsl` (the faces of a grain, and what it is made of) and `common.wgsl` are put before most others. `air.wgsl` the sky, `ground.wgsl` the sand at every distance, `tile.wgsl` the heap, `rock.wgsl` rock and how it chips, `beside.wgsl` its shadow, and the sand piled up beside it, `streamers.wgsl` sand that runs over the ground, `running.wgsl` how the piece it does that on is laid over all of the land, `plume.wgsl` and `slice.wgsl` the air behind a crest, `smoke.wgsl` what it carries as one sees it, `slides.wgsl` sliding sand, `wind.wgsl` the wind that grows dunes, `map.wgsl` a land from above, `haze.wgsl` the air before the land, `hop.wgsl`, `hops.wgsl` and `hopping.wgsl` grains that fly: where they are, and how they look, `upscale.wgsl` GSR 2, `blur.wgsl` what is out of focus, `glare.wgsl`, `final.wgsl` exposure and the photo look.

`web/` is the page round it, `native/` pictures and timing, `wallpaper/` what the app needs to know about the scene, `study/` the first experiments, in Python.

## Good to know

- The sky is dustier than the sunlight, on purpose. Real dust that thick would take the shadows away; photos show both, and so does this. See `PLAN.md`, section 2.
- What a pixel covers on the ground is worked out in the shader and not asked of the graphics card, which is wrong along the edges of patches. That is what keeps ripples and grains from flickering.
- A flash that is smaller than a pixel blinks with every move, and out of focus it blinks as a whole disc. So a face in the heap flashes only where the picture of the heap does not mix it with its neighbor, and from where faces are too small or too blurred, `glitter` scatters glints that are a pixel wide and lie still on the ground.
- Noise from a picture has kinks. Bend ripples with it, and rows of dark dots appear. Ripples are bent by sums of sines.
- A pattern that is turned by the slope at each point closes to rings where the ground bends. `tongues` in `ground.wgsl` shows a way round that.
- Browsers check WGSL more strictly than wgpu does: no `a*b ^ c` without brackets, for one. After a change to a shader, open the page once.
- The places stand on crests that are a meter wide. Grow the first land differently, or change its bedrock, and they have to be found again by hand, and then `blow sights` has to be run; on new lands `spots.rs` and `lookouts.rs` find them.
- The lamp takes its pictures of the rocks with the same program that places them for the eye, but with other numbers at the same binding. So nothing that both use in `rock.wgsl` may ask for `f`.
- A wall that is made anew for an eye that comes nearer has other triangles. Whatever hangs on a triangle and not on where a point lies in the rock jumps then.
- The ground is worked out relative to the eye. More than 2 km from the corner of the land, 32-bit numbers go in steps of 0.24 mm, and that is the size of a grain.
- The wind has a clock of its own (`Scene::clock`), which runs faster in a strong wind. Whatever repeats with it has to come round after 8192 of its seconds, or the picture jumps then. Sand slides by real time.
- What the wind carries and what slides goes on only while somebody looks. `core/data/slides.bin` is how a slip face looks after a minute of slides, so that it is not smooth when one arrives. After a change to `slides.rs`, `native` makes it anew with `slid=`.

## Whose work is in it

`core/src/shaders/upscale.wgsl` is Snapdragon Game Super Resolution 2, rewritten in WGSL and changed for this scene. Copyright (c) 2023-2024, Qualcomm Innovation Center, Inc., under the BSD 3-clause license. Its full text has to stay with the code and with every copy of the scene: it stands at the head of that file, and as `gsr2-license.txt` beside it, which goes along with the page and the app.
