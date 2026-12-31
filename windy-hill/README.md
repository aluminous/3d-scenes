# Windy hill

A live hillside in the style of a hand-inked anime background: tall clouds, wind moving through grass, rocks that break in flat slabs, and nine places to see it from, one of them in the air. The hours run from noon over dusk and night to dawn.

A core in Rust draws it with WebGPU (wgpu). There are no image files and no models: everything is worked out while it loads. Thin shells carry the core: a web page, an Android live wallpaper (`../wallpaper-app/`), and a program that takes pictures without a window.

It began as a WebGL 2 page in plain JavaScript, which the port was measured against. Since December 2026 that page is only in the history: `git show 58ba7ed:windy-hill/parts/30_main.js`, for one. How the port went, what is held back and why: `PROGRESS.md`.

## Build

Rust 1.97, and for the web page the target `wasm32-unknown-unknown`, `wasm-bindgen` 0.2.130 and `wasm-opt`.

- `web/build.sh OUT` makes the web page: static files, to be served over http.
- `cargo run --release -p native -- OUT cliff:place=3,hour=0.6` writes `OUT/cliff.png`. `native/src/main.rs` lists all keys; `frames=10` also measures how long each pass takes.
- `cargo run --release -p native --bin wallpaper -- check` runs the calls that the wallpaper app makes, with odd sizes, hours and settings, and checks that another resolution moves nothing. With `OUT.png` instead of `check` it takes a picture as a phone would show it.
- `cargo test -p windy-hill` checks what is easily broken unseen: that flights stay above the ground, by oneself too, that one lands only on dry ground, that no rock reaches out of the ball by which it is left out, and the places and hours of the wallpaper.
- `python3 tools/compare/diff.py BEFORE.png AFTER.png OUT.png` says how far two pictures differ, and `node tools/compare/web.js PAGE OUT cliff:place=3,hour=0.6` takes pictures of the built page, with the same keys.

## Controls

The same on the page, in the Android app and in the Mac window; behind the icons of a home screen it only plays. `../controls/` says what hands do in every scene.

- W A S D, up and down arrows, or the left thumb in the app: walk. Shift hurries.
- Drag, or left and right arrows: look. Wheel or two fingers: zoom. A flick sends a gust, and the pointer stirs grass and water.
- E and Q: up and down. E takes off anywhere, and with the gulls either key leaves their way. Q lands where one can stand; over water and off the cliff one stays in the air.
- With the gulls, W and S are faster and slower, A and D to the side.
- 1 to 9: the places. Space: pause; the visitor can still move. On the page also T: the round trip, H: hide the controls, M: the sound of the wind.

The round trip ends when somebody walks or looks, and goes on when it is picked again.

## What is where

`core/` has no browser code, no window and no clock of its own.

- What there is: `land.rs` the lie of the land, `places.rs` what stands where, `views.rs` the nine places, `world.rs` all of it together, `fields.rs` and `country.rs` the open country, `isles.rs` the islands with their lighthouse, `flowers.rs`, `clouds.rs`, `palette.rs` the colors of the hours.
- What it is made of: `rocks.rs` and `quarry.rs` (rocks are carved on the graphics card), `geometry.rs` trees and shrubs, `craft.rs` things made by hand, `leaves.rs`, `textures.rs` and `atlas.rs` the textures, `ground.rs`, `stage.rs` all meshes.
- What moves: `visit.rs` and `flight.rs` the visitor and the gulls, `crops.rs` grass and flowers, `stir.rs` what a finger leaves behind in grass and water, `petals.rs`, `starlings.rs`, `spray.rs`, `lamps.rs` the light of fireflies, `mist.rs`, `panorama.rs` the clouds.
- How it is drawn: `scene.rs` one frame from start to end, `programs.rs` what everything is drawn with, `page.rs` the last passes, `patches.rs` leaves out what cannot be seen, `crowns.rs` puts the nearest leaves first, `props.rs` picks how finely, `gpu.rs` helpers over wgpu.
- `wallpaper.rs` the scene as a live wallpaper: the calls of `../wallpaper-app/INTERFACE.md`.
- `shaders/` pieces in WGSL, joined in `shaders.rs`.

`web/` is the page round it, `native/` pictures, timing and the check for the wallpaper, `wallpaper/` what the app needs to know about the scene.

For tests, `window.__OPT = {manual: true}` before the page's script lets it stand still and hands over `window.__hill`.

## Good to know

- Some rules exist twice, in Rust and in WGSL, and must give the same answer, or things float, sink or change as you come closer: the noise, the fields and woods, the river, the edge of the tarn, the shore, when a line of surf comes in, where the ground is bare, the choice of flowers, and where the lamp of the lighthouse is (`isles.rs` and `places.wgsl`).
- Pictures are kept with the bottom row first until the last pass, as WebGL does it, because the shaders were made that way.
- Browsers check WGSL more strictly than wgpu does. After a change to a shader, open the page once: all programs are made while loading, so one look finds every mistake.
- It was written with software drivers only. In the wallpaper app it has since run on a phone with an Adreno 830 and on an Apple M5; `PROGRESS.md`, `../wallpaper-app/PROGRESS.md` and `../wallpaper-app/macos/README.md` have the speed and what was wrong there.
