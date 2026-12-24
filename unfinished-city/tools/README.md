# Tools

Checks for The unfinished city. They open the scene in headless Chromium with
[Playwright](https://playwright.dev). You need Node 20 or later and, once:

    cd unfinished-city/tools
    npm install
    npx playwright install chromium

Every tool explains itself with `--help` and exits with 1 when it finds a fault.
Without a graphics chip Chromium draws in software, which works but is slow.

They work on both versions of the scene: the first one, in JavaScript and WebGL,
which is what they open unless told otherwise, and the port in Rust and WebGPU.
For the port, run `web/build.sh` and name `web/dist`.

## compare.js: does it still look the same?

Paints the same views with two copies of the scene and measures how far apart
the pictures are. To compare your changes with the last commit:

    git worktree add /tmp/before HEAD
    node compare.js /tmp/before/unfinished-city --save
    git worktree remove /tmp/before

And the first version with the port:

    node compare.js .. ../web/dist --save

On one machine a view always comes out the same, so whatever it reports comes
from the code. The numbers do not say whether a change can be seen. Look at the
difference picture in `shots/` for that: rounding is a scatter of dots along
edges, a real change is a patch.

For a version that is not a web page, `--save` gives the pictures to match. The
size, the amount of detail and the moment in the camera move are all fixed.
The port can also draw without a browser: see `core/examples/draw.rs`.

## motion.js: does anything pop while the camera moves?

The engine skips whatever stands behind something else, judging from a frame or
two ago. This paints moving shots with and without that and compares every
frame:

    node motion.js                              two sheets, cruising and in fast flight
    node motion.js --sheets=3,8 --moves=whip    others
    node motion.js --scene=../web/dist          the port

## controls.js: does everything still work?

Works the page as a reader would: buttons, dragging, pinching, keys, reduced
motion, flying at walls, resting when held still, changing size and losing the
graphics card.

    node controls.js              everything, a few minutes in software
    node controls.js touch        only the phone
    node controls.js mouse keys   only the keyboard

`page.js` holds what the three share, and `scene.js` the handles by which they
work either version.
