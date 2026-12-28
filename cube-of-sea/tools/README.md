# Tools

Checks of the scene, to be run from `cube-of-sea/`. All that open a page need Node 22 or later and
[Playwright](https://playwright.dev) with its Chromium. Once:

    npm install -g playwright
    playwright install chromium

And so that the scripts find it:

    export NODE_PATH=$(npm root -g)

The scripts in Python need numpy, and Pillow for the pictures. The examples in `core/` need Rust, and a Vulkan driver for the
pictures. Without a graphics chip everything is drawn in software, which works but is slow.

## test-web.mjs: does it do what people expect?

    node tools/test-web.mjs                     the page in web/dist: run web/build.sh first
    node tools/test-web.mjs mouse switch        only some parts of it

It uses the page with a mouse, fingers and the keyboard and checks that it follows: the yacht, the water, the view, the
animals, the controls, the choice of a cube, loss of the graphics, a wish for less motion, the motion of a phone, and what it
says where there is no WebGPU.

Every check prints a line with PASS or FAIL, and so does every error in the page. At the end comes a count, and the exit code
is 1 if anything failed. The parts are listed at the top of the script; all of them take three to five minutes. With
`PICTURES=<folder>` in the environment it also saves pictures of the page.

## speed.mjs: how long does a page take for a frame?

    node tools/speed.mjs
    node tools/speed.mjs high 1280 800

With `#speed` at the end of its address the page measures itself, cube by cube. That is meant for a real device, just open it
there. This script does it in software, to compare with another run.

## pictures.rs, compare-pictures.py: does it still look the same?

    (cd core && cargo run --release --example pictures -- /tmp/before)
    (cd core && cargo run --release --example pictures -- /tmp/after)      once something has changed
    python3 tools/compare-pictures.py /tmp/before /tmp/after /tmp/differences

The 20 pictures listed in `pictures.txt`, or those whose names begin with what stands after the folder. With `FRAMES=5` in the
environment it also tells how long a frame takes. They leave out the shoal of small fish in the deep, unless `SHOAL=1` is set.

`browser.mjs` holds what the scripts that open a page share.
