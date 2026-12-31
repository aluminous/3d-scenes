# Progress

State of 25 December 2026. The scene is finished, reviewed four times by fresh eyes, and optimized. Work on it is suspended.

## Needs a person

- How fast it runs on a graphics card and on a phone. Here everything was drawn in software, which shows which of two versions is faster, but not how many frames a second anyone will see. The gear button shows them.
- A look in Safari and Firefox. It has only run in Chromium.

## Done

- The yard, its page, sound, eight viewpoints, any hour, rain and wind, doors, walking and flying with mouse, keys or touch.
- Four rounds of code review: about 135 findings, all clear-cut ones fixed. The rest is listed below with reasons.
- Light enters a container through its doors only, also once a visitor opens one, on the ground or up on a stack. It used to come through the thin walls and the roof. This goes for the four open ones nearest to the visitor and fades in between 16 and 10 m, or closer by when a fifth one is near.
- Optimized. Software drawing, first pushed version against now:

| | before | now |
|---|---|---|
| One picture of the alley, best quality, 1280 × 720 | 1459 ms | 736 ms |
| The same for phones, 640 × 360 | 756 ms | 302 ms |
| Triangles in that view, best quality and phones | 2.10 and 1.03 million | 1.01 and 0.55 million |
| Triangles drawn into the shadow maps each frame | 2.44 and 1.93 million | 0.45 and 0.28 million |
| Graphics memory, 1920 × 1080 and phone | 335 and 88 MB | 243 and 63 MB |
| Program memory, 1920 × 1080 and phone | 157 and 53 MB | 92 and 36 MB |
| Ready after, 1920 × 1080 and phone, on a second visit | 2.2 and 2.3 s | 1.5 and 1.2 s |

- Per frame the page itself needs under 1 ms of the processor. The rest is up to the graphics card.
- The page asks for its program at once instead of after two rounds of scripts. On a slow line (150 ms there and back, 9 Mbit/s) the scene is ready 0.2 s sooner.
- One redraw of the sky, due every 8 to 41 pictures, costs a third less than it did. A turned phone no longer needs 59 MB more for a moment.

## Next

Nothing is open in this folder. Bringing the scene to other platforms happens in `../wallpaper-app`.

## Choices made

- Phones and tablets draw 60 frames a second, to save the battery. All others follow the screen. The settings offer other rates, and a fixed resolution, which is then a share of what the screen really has.
- The page, the Android app and the Mac window are controlled alike: `App::obey` takes what the hands did, as `../controls` tells it. Space holds still whatever moves by itself, while doors, flights and the visitor still move. The tour waits.
- In the app a hand ends the move between views. It starts again once that setting or the view is chosen anew.
- On the page, automatic quality starts from the card's name, times a few pictures out of sight, then moves resolution and foliage detail before it changes the tier. After a passing slowdown it climbs back once. In the wallpaper the app measures instead and only says how much to draw: the scene then works out fewer pixels, fills in the rest over several frames as ever, and leaves out small foliage. The finished picture shrinks too, by the square root of the share, as putting frames together, glow and grading cost the same for each of its pixels; what has been gathered is stretched to the new size, and the glow keeps its own. On a Mac (Apple M5, 2560 x 1600, high) a frame at a share of 0.42 takes about 4.4 ms instead of 6.3. On the page the picture keeps its size. At a resolution that somebody chose, it does so in the app too, and all foliage stays.
- At the lowest quality the yard is grown without the finest plants, which saves most of the memory for leaves. Whoever then asks for more gets another yard, with all of them, and goes on where they were: on the page behind the picture from the start, in the app as with other scenes that are made again. Between the other qualities nothing has to be grown.
- All detail levels of a plant share the same limbs, big leaves and fronds, so nothing drops out as the visitor walks away. That changed the shape of every plant a little, once.
- Rain does not make each leaf reflect its surroundings. Wet leaves only shine more.
- When the clock jumps by hours, the light in the shade starts anew instead of blending over from the old hour.
- Beyond the yard, light in the shade comes from the open sky.
- Upright screens see at a wider angle: 76° instead of 62° from top to bottom on a phone. Their first view turns to the lettered wall and has a loading picture of its own. The wallpaper keeps the narrow angle with `App::narrow`.
- The great wall wears clearer paint and less rust than the rest of the yard, and the haze over its pond is thinner. The colours should carry that view.
- Viewpoints on foot stand where a walker comes to rest, so nothing sinks or slides on arrival.
- Boxes are entered and left only at the end with the doors, even where a slow frame would push a runner through a wall.
- The code is formatted with `cargo fmt` and the settings of the folders next door. Two tables keep their long rows.

## Held off, with reasons

- Compiling the 26 shader programs side by side on a first visit. The browser can do that, but wgpu has no call for it, so it would take a detour around wgpu. The browser already compiles them while the yard is being built, so only the time left over after that can be won, and only a real phone can tell how much that is.
- Colours in 32 instead of 64 bits while drawing. It saves about an eighth of the memory traffic, but dark skies may show bands, and not every browser can do it.
- Vertices of 20 instead of 28 bytes. It saves about 18 MB on computers, but touches every plant and shader.
- Sending plants to the graphics card one kind at a time. It lowers the memory needed while loading by 4 to 9 MB, for about 40 more lines.
- Asking older Firefox and Chromium versions for a graphics device in a way that they understand. It means patching one of the browser's own functions, for few visitors.
- Walking on when a flight was broken off right inside the wall of a box. The keys then stay dead until the visitor rises or picks a viewpoint. That takes a touch at the wrong hundredth of a second (2 of 65,000 moments tried), and the easy way out would let runners through walls again.
- Light in a container that was opened and shut again. It stays as if the doors were open. That matters only to visitors who shut themselves in, and needs the solid block for the light probes to come back.
- The last bit of light through the side walls of an open container, up to 17 % on its middle line. The probes stand 1.33 m apart and a container is 2.4 m wide, so it takes a finer grid to be rid of it.
- Placement that is the same to the last bit everywhere. Sine and cosine differ in the last digit between platforms, so a few small plants may stand elsewhere on a phone than on a computer.

## Looked at and left as it is

- Vector instructions (SIMD) in the web program: no faster at the start or per frame, and a file 8 % larger.
- All detail levels switching a quarter earlier: 18 % fewer triangles, but visibly thinner crowns.
- Fewer kinds of tree ferns and slim trees: 4 to 8 MB less, but less variety.
- Trees split into parts that can be left out one by one: 8 to 27 % fewer triangles at best quality, but more draw calls and a good deal more code.
- A smaller blur for the shade in corners: a little faster, but grainy.
- A depth picture on the processor to find what is hidden: saves as many triangles as joining the boxes, but costs time in every frame.
- Light that might tremble while the clock runs: it does by 0.15 to 0.3 %, too little to see.
- Shadows that might be missing for a moment at the edge of the picture in a fast turn: none are.
- The ground is drawn in patches, only those in view. That leaves out up to 37 % of the triangles on an upright phone, but makes no difference in software. Only a phone can tell what it brings.

## What the wallpaper calls

`../wallpaper-app/scenes/shipping-yard` uses this crate without default features and maps it to the calls of `../wallpaper-app/INTERFACE.md`. These have to keep working:

- `scene::Builder::new(light).finish()`, `app::App::new(yard)`
- `App`: `own_time`, `hour_to`, `tour`, `set_tour`, `raining`, `windy`, `place`, `go`, `settle`, `narrow`, `aspect`, `aside`, `obey(&Moves)`, `update(seconds)`, `yard.world.bank.drop_data()` (`yard.world.drop_data()` frees the ground as well, 2 MB more)
- `render::gpu::Gpu { dev, q }`, `render::Quality::tier`, `render::Renderer`: `new`, `set_quality`, `quality.detail`, `resize`, `frame`, `gpu.target`

`src/` holds no browser code outside `web.rs`.

## Blocked

Nothing.
