# Tabletop city

A generated city seen from the air through a tilt-shift lens, so that it looks like a model on a table. There are six places: a river city, a harbour, hills, islands, ringed canals and a mountain valley. Each comes as a white and blue paper model or with realistic materials, by day, at golden hour and at night. Up close there are people, crossings, signals and traffic that keeps to the rules.

It exists twice:

- **In Rust with WebGPU** (`gen/`, `core/`, `web/`, `native/`, `wallpaper/`): for the web and as an Android live wallpaper, from the same core. This is the version to work on.
- **The original** in JavaScript with three.js and WebGL 2 (`src/`): the reference for how everything should look, and what browsers get that cannot run the Rust version. A repair that both need goes into both.

`PROGRESS.md` says what has been measured and what is still open.

## Build and run

You need Rust with the `wasm32-unknown-unknown` target, `wasm-bindgen` 0.2.130 and Python 3; `wasm-opt` from binaryen makes the page a little smaller.

    web/build.sh OUT                          the web page as static files; serve them over http
    sh build.sh                               the original as one file, index.html
    cargo test -p tabletop-city               the renderer on a device that only checks what it is told; with
                                              `-- --include-ignored` also 100,000 frames of random changes
    cargo run --release -p native -- OUT a:place=hills,style=1,light=night b:view=street
                                              pictures without a window; the keys are in native/src/main.rs
    cargo run --release -p native -- OUT a:rays=all,style=1,steps=30
                                              the same with rays, see below; the light has settled after 30 steps
    cargo run --release -p native -- OUT a:gsr2=0.5,small=1,steps=30
                                              with GSR 2, see below, and half as many pixels along each edge
    cargo run --release -p native --bin wallpaper -- OUT.png hour=20 page=0.2
                                              the wallpaper as the app shows it

`--profile quick` builds faster, for checking changes. Without a graphics card, a Vulkan driver in software does (lavapipe or SwiftShader; `VK_DRIVER_FILES` picks one).

## What is where

- `gen/` makes the places, their streets, traffic and people: only numbers, no graphics. Its `lib.rs` has a map of the modules.
- `core/` lights the city, moves the camera and paints it with wgpu. No browser code, window, thread or clock. `scene.rs` puts a frame together, `stage.rs` holds and draws the city, `forest.rs` lets a compute shader pick the trees, `shade.rs` keeps the maps of shadows, `lens.rs` is what happens to the finished picture. `rays.rs` and `finder.rs` are for graphics cards that can trace rays, `series.rs` and `moves.rs` for GSR 2. The shaders are in `core/src/shaders/`.
- `core/src/wallpaper.rs` is what the Android app calls; `wallpaper/` has its settings and its thumbnail. The app is in `wallpaper-app/`, next to this folder.
- `web/` is the shell for browsers: `src/lib.rs` hands the core to `page.js`, which has the controls. The page's HTML and styles are those of the original.
- `native/` has the tools that take pictures and measure time.
- `src/` is the original. The number at the front of a file gives its place in the page; all files share one scope. `page.html` has controls and styles, `places.webp` the pictures in the place picker. `00` to `12` are maths, geometry and shorelines, `20` to `29c` the places, `30` to `32` materials, sky and shaders, `40` to `48` all that moves, `50` the lens, `60` light, camera and controls.
- `tools/` compares both versions. `numbers.mjs` runs the generators side by side and shows the first number that differs, `pictures.mjs` takes the original's pictures with the keys of `native`, `page.mjs` clicks through the web page.

## More than the original

The Rust version looks the same as the original by day. It adds:

- **Night**: headlights that shine on the road, red light behind vehicles that brake, warning lights on masts and high roofs, windows that go on and off now and then.
- **Blur**: points of light out of focus become discs, as in a real lens.
- **Wallpaper**: the light changes little by little all day long, with a dawn, a sun that wanders and a dusk (`by_the_clock` in `core/src/light.rs`). The home screens shift the view, and tilting the phone moves the camera a little; without either it looks right too.
- **In your hands in the app, too**: where the city is not behind icons, it does what fingers, mouse, keys and sticks ask for, as on the page (`Wallpaper::obey`; `controls/` next to this folder says what they mean). Round trips and drifting end with the first touch and begin again when another view is chosen.
- **Fewer pixels when nobody would see them**: the app says what share of its resolution the wallpaper draws at (`Wallpaper::scale`), and camera, clock and city go on as they were. With GSR 2 only the part that is drawn shrinks at first, and the picture itself below two thirds; without it the whole picture does, and the display stretches it. The page judges for itself how fast the graphics card is (`adapt` in `web/page.js`).
- **Less work**: a compute shader picks trees one by one and how finely each is drawn (the original does it for whole groups), shadows of all that stands still are kept while the view hardly moves, and walls that face away are left out. On phones the blur far from the focus and textures on slanted surfaces cost less.

## Rays

On a graphics card that can trace rays, three things no longer have to be guessed. `Quality::traced` says which of them are found out that way.

- **`sky`**: how much light comes from all sides, from the sky, sunny walls and lit windows. Otherwise it follows from how high the houses around stand, and the lens darkens corners.
- **`sun`**: what stands in the light of the sun or the moon. Edges of shadows get wider the further away the thing is that throws them. Otherwise that comes out of maps of shadows, whose edges are about equally soft everywhere.
- **`mirrors`**: what glass and water mirror. Otherwise windows know only how high the houses are, and for water the lens looks in the finished picture, which knows nothing of what is hidden or beyond its edge.

The device has to be made with `Features::EXPERIMENTAL_RAY_QUERY` and with `limits_for_rays()`. Without that feature everything is drawn as always. No browser has it. `native` shows what rays do, and so does the wallpaper app, which has a switch for them on Android and on a Mac (`wallpaper-app`).

- `rays.rs` keeps the city a second time, as nets round its triangles: one scene for what stands still, made once, and one for what moves, made for every picture. People bend, so there are nets for ten poses, and everybody gets the one that fits best.
- `finder.rs` sends out all rays in passes of their own, before the city is painted. The shaders that paint it only look up what has been found. They must not trace rays themselves: on an M5 that made them several times slower, even where no ray was ever sent out.
- There are two files of shaders for each of the three, with the same functions in both: one ends in `_guess`, the other in `_traced`. `shaders/rays/met.wgsl` repeats what the materials say, without their fine patterns, so a change of a material belongs there as well.

## GSR 2

Qualcomm's Snapdragon Game Super Resolution 2, which is made for the graphics chips of phones, puts a picture together out of this one and those before it: only a part of its pixels is drawn, each time at other spots (`Quality::gsr2`, `Scene::resize_from`). The wallpaper draws half as many along each edge as it shows, and shows a fifth more than without. It needs no feature of the device, and is most worth it together with rays, for then each pixel costs more. `PROGRESS.md` has the numbers.

- `series.rs` says where in its pixels each picture is drawn, and how the camera has moved since the one before.
- `moves.rs` finds out how far vehicles, trains, boats and people have come. The generator lists them anew each time, so each has to be found again in the list before.
- The lens puts the pictures together before it blurs them: `shaders/lens/ways.wgsl` and `gsr2.wgsl`, written after Qualcomm's version of two fragment shaders. `gsr2.wgsl` says at the top what is different here.
- Whatever changes with the size of a pixel, such as patterns that fade out, goes by the pixels that are shown: `frame.fine` in the shaders.

It has a license of its own, `core/src/shaders/lens/gsr2-license.txt`, which has to come along with every program that contains it.

## Good to know

- Metres, x east, y up, z south.
- A place and a number always give the same city, in both versions: `#harbour-42`. Every place opens with number 7, and the views were tuned on that one.
- Random numbers are drawn in a fixed order, and all houses of a city share one stream of them. One more or one less changes every city. For anything new, begin a stream of its own (`Rng::new(seed + n)`) or use `hash2`.
- The generator computes in 64-bit floats and takes its sines and powers from `libm`, so that every device gets the same city. Browsers round their own a little differently. For some numbers the original therefore shows another city than the port.
- Relief exists twice: smooth ground for the realistic look and stacked card for the paper one (`gen/src/land.rs`). Check changes to roads and ground in both.
- Pictures are painted with their lowest row first, as in WebGL; the last step of the lens turns them upright.
- The clock of the shaders starts again every 10,000 seconds. Whatever they move must fit into that a whole number of times.
- Shaders must not pick from an array of constants with a variable: naga makes code of it that some Vulkan drivers refuse.
- For tests, set `globalThis.TABLETOP = { still: true, place: 'hills', seed: 42, mode: 1, light: 'night' }` before the page's script runs. The page then stands still until `globalThis.tabletop.frame(seconds)` lets time pass (in the original: `frame(time, step)`).
- No building copies a real landmark. The dense river city is the one to compare before and after a change.
- The core has run on one graphics card, an Apple M5, without a browser; `PROGRESS.md` has its speed there. Phones have not been measured, and Safari and Firefox have not been tried.
