# Drawing without a window

Every scene has a tool that draws it without a window or a browser, writes PNG files, and in most scenes says how long a frame takes.
Use it to see what a change does: draw the same pictures before and after, and compare them.

## On a machine without a graphics card

A Vulkan driver in software does. Mesa's lavapipe calls itself "llvmpipe" and is the one to take. On Ubuntu:

    sudo apt-get install -y mesa-vulkan-drivers
    export VK_DRIVER_FILES=/usr/share/vulkan/icd.d/lvp_icd.json

SwiftShader, which comes with Chromium, works as well, but took about four times as long in the one scene that was compared
(tabletop-city), and cannot trace rays. With a graphics card leave `VK_DRIVER_FILES` alone.

## The tools

Run these in the scene's folder. Each tool's source says at its top what else it takes. Small pictures are enough to compare, and quick.

| Scene | Example |
|---|---|
| archipelago | `cargo run --release -p native -- 280 180 1 8.5 0 -0.62 5 4x.05,2x.05 OUT.png` |
| brutalist-city | `cargo run --profile quick -p native -- shots tools/shots.txt OUT` |
| cube-of-sea | in `core`: `cargo run --release --example pictures -- OUT` |
| italian-countryside | `cargo run --profile quick -p native -- --size 320x180 "OUT.png:view=1,hour=9,frames=12"` |
| poolrooms | `cargo run --profile quick -p native -- OUT a:kind=Rotunda,size=320x180` |
| rolling-dunes | `cargo run --profile quick -p native -- OUT a:place=1,hour=18.2,size=200x300` |
| shipping-yard | `cargo run --profile fast --bin shot -- view=1 hour=19 size=320x180 out=OUT.png` |
| six-forests | in `rust`: `cargo run --release -p shot -- ../assets VIEWS.json OUT --size 240x135 --tier low` |
| tabletop-city | `cargo run --profile quick -p native -- OUT a:view=street,size=320x180` |
| tropical-seaside | `cargo run --profile shot -p cove-shot -- --size 320x200 --quality test "OUT.png:view=0,hour=17.6"` |
| unfinished-city | `cargo run --release -p unfinished-city-core --example draw -- OUT 320x200x1 0:3` |
| windy-hill | `cargo run --profile quick -p native --bin native -- OUT a:place=2,size=320x180` |

No list of views for six-forests is kept in the repository. This one will do, and `crates/shot/src/views.rs` says what the names mean:

    [{"name":"a","pos":[0,0,0],"yaw":0.3,"pitch":-0.05,"focal":35,"f":4,"focus":20,"hour":10,"weather":"clear","w":[0.3,0.001,30,0.1,0.2,0,0,0.3],"wet":0,"pool":0,"snow":0,"ev":0,"time":12,"gust":[0,0,0],"jit":3,"flown":0,"drift":[0,0],"shut":0.5,"frames":3,"dt":0.033}]

## What to know about lavapipe

- **The same code draws the same picture, to the last bit**, in every scene but unfinished-city, where two runs differ by a few
  steps of 255. So any other difference comes from the change.
- **It traces rays**, which two scenes can use: tabletop-city with `rays=all`, brutalist-city with `rays=lamps,sky,bounce`.
  With `mirrors`, and so with plain `rays`, brutalist-city crashes the driver (Mesa 25.2.8).
- **Its times say nothing about a graphics card.** They only show when a pass suddenly has much more to do. At 320x180 on four cores a
  frame of the two cities takes 0.1 to 0.2 s, with rays 0.2 to 0.35 s.
- It does not show faults of phones' drivers or of Metal, and pictures from a real card may differ a little.

## In code

`headless::open` gives a device with the features and limits that a scene asks for, `canvas` something to draw on, `save_canvas`
a PNG file and `bytes` the pixels. A new scene's tool should use these; `windy-hill/native/src/lib.rs` is a short example.
