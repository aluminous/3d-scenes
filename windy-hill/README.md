# Windy hill

A live hillside in the style of a hand-inked anime background: tall clouds, wind moving through grass, rocks that break in flat slabs, and nine places to see it from, one of them in the air.

WebGL 2, no libraries and no image files: everything is worked out by the page itself. The only thing it loads is a typeface, Klee One from Google Fonts, and it does without if that fails.

A port to Rust and WebGPU is under way in `core/` and `native/`: see `PROGRESS.md`. What follows is about the original page.

## Build

`bash parts/build.sh` joins the files in `parts/` into `index.html`, one page that opens as it is. That page is build output, so it is not kept here.

## What is where

The number at the front of a file gives its place in the page.

- `00_head.html` title, buttons, sliders and styles.
- `10` to `19` the shaders, all collected in the object `S`: shared code, ground and water, rock, grass, trees and far country, sky and clouds, finishing passes, the tarn, flowers, gulls.
- `20` to `27` the world, worked out in JavaScript at the start: land, colors by hour and the nine places (`VIEWS`), fields and woods, shapes, rocks, the newer places, things made by hand, flowers, the flight.
- `30_main.js` renderer, camera and controls.

## Good to know

- Some rules exist twice, in JavaScript and in the shaders, and must give the same answer, or things float, sink or change as you come closer: `h3`, `rnd3`, `fieldWarp`, `woodAt`, `riverAt`, `lobes`, `tarnAt`, `shoreAt` (`onShore` in the shaders), `bare`, and the choice of flowers (`bed` and `S.flower`).
- Rocks are carved once, at the start, with transform feedback (`S.bake`). With a graphics card that should be quick; without one it is the slowest part of loading.
- For tests, set `window.__OPT = {manual: true}` before the page's script runs. The page then stands still and hands over `window.__w`, with which a script can choose a place, step time and draw. `view`, `tod` (hour, 0 to 1), `dpr`, `dens` (grass), `pano` (width of the painted sky), `msaa` and `fast` (paint the sky once, not twice) can be set the same way.
- Its speed on a real graphics card has not been measured, and it has not been tested in Safari.
