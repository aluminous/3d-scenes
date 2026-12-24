# Tools

Checks of the scene, to be run from `cube-of-sea/`. All that open a page need Node 22 or later and
[Playwright](https://playwright.dev) with its Chromium. Once:

    npm install -g playwright
    playwright install chromium

And so that the scripts find it:

    export NODE_PATH=$(npm root -g)

The scripts in Python need numpy, and Pillow for the pictures. The examples in `core/` need Rust, and a Vulkan driver for the
pictures. Without a graphics chip everything is drawn in software, which works but is slow.

## test-webgl.mjs, test-web.mjs: does it do what people expect?

    node tools/test-webgl.mjs                   the original, in webgl/
    node tools/test-web.mjs                     the port, in web/dist: run web/build.sh first
    node tools/test-web.mjs mouse switch        only some parts of it
    node tools/test-webgl.mjs <folder> keys     another copy of the original

They use the page with a mouse, fingers and the keyboard and check that it follows: the yacht, the water, the view, the
animals, the controls, the choice of a cube, loss of the graphics, a wish for less motion, the motion of a phone, and the
original as a stand-in where there is no WebGPU. The part `fits` of the first one looks at the layout, which both pages share,
in 35 sizes of the window. It loads the web font, so it needs the network.

Every check prints a line with PASS or FAIL, and so does every error in the page. At the end comes a count, and the exit code
is 1 if anything failed. The parts are listed at the top of each script; all of them take three to five minutes. With
`PICTURES=<folder>` in the environment `test-web.mjs` also saves pictures of the page.

## speed.mjs: how long does a page take for a frame?

    node tools/speed.mjs
    node tools/speed.mjs high 1280 800

With `#speed` at the end of its address the page measures itself: every cube, with WebGL and with WebGPU. That is meant for a
real device, just open it there. This script does it in software, where the two do not compare: Chromium has one driver for
WebGL and another for WebGPU. For that let both draw pictures with `FRAMES=5`, as below.

## numbers.mjs, compare.py: does the port work out the same?

    node tools/numbers.mjs webgl/js /tmp/original
    (cd core && cargo run --release --example numbers -- /tmp/port)
    python3 tools/compare.py /tmp/original /tmp/port

The grounds, the shapes, and how everything moves in a few scripted scenes. Needs no browser. `QUALITY=low` or `high` in the
environment of the first two chooses another quality than medium.

The shapes are those of the original here, before they are made lighter for drawing. Their triangles are compared in any order.

## pictures.mjs, compare-pictures.py: does the port look the same?

    node tools/pictures.mjs webgl /tmp/original
    (cd core && cargo run --release --example pictures -- /tmp/port)
    python3 tools/compare-pictures.py /tmp/original /tmp/port /tmp/differences

The 20 pictures listed in `pictures.txt`, or those whose names begin with what stands after the folder. With `FRAMES=5` in the
environment the first two also tell how long a frame takes. The port leaves out the shoal of small fish in the deep, which the
original does not have, unless `SHOAL=1` is set.

`browser.mjs` holds what the scripts that open a page share.
