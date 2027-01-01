# Controls

What the scenes share: how one moves in them, and how they keep pace with the graphics card. It is the same on the web, in the Android app and on a Mac, because all three use this code. No dependencies, and no knowledge of a browser, a phone or a graphics card.

- `src/hands.rs` takes in fingers, mouse, wheel, keys and game controllers, and gives out `Moves` once per frame: walk, turn, rise, come closer, tap.
- `src/beat.rs` picks the pictures of the screen that get a frame, for 30 or 60 a second or as many as the screen shows.
- `src/pace.rs` trades resolution and detail for a steady frame rate, or keeps to a resolution that somebody chose.
- `src/panel.rs` is what the controls on the screen say to a scene, and it to them.
- `web/hands.js` hangs the first of these on a page. `web/panel.js` and `web/panel.css` make the controls on the screen. The build scripts of the pages that use them copy them along.

## What does what

| Mouse and keys | Touch | Game controller | |
|---|---|---|---|
| W A S D, up and down arrows | push in the lower left | left stick | move |
| drag, left and right arrows | drag | right stick | look around, or turn the model |
| E, Q | buttons at the right | shoulder buttons | up and down; lifts off where one can fly |
| Shift | push all the way | push all the way | hurry |
| wheel, pinch on a trackpad | two fingers | | closer and away |
| drag with the right button | two fingers | | move the picture along, in models and maps |
| click, twice to go there | tap, twice to go there | | touch what is there |
| Space | | Start (Android) | stand still, or go on |
| 1 to 9 | | | places or views |
| T, H, F, M | | | tour, hide the controls, full screen, sound, on pages that have them |

Keys go by their place on the keyboard, so they lie together on every layout.

What "move" means is up to the scene. One walks in the yard, on the hill and in the forests, flies in the unfinished city, changes the pace along the avenue of the brutalist city, walks or flies over the rolling dunes and through the Italian countryside, slides over the tabletop city, walks and swims through the poolrooms, and steers the yacht in the cube.

## Use it in a scene

The core takes a `Moves` and does with it what suits it. `moves.on` is 0 behind the icons of a home screen, where the scene only plays. While nobody does anything (`!moves.busy()`), it may play by itself; nothing may fight a hand.

- In the app, `Input.moves` brings them (see `wallpaper-app/INTERFACE.md`).
- On a page, the class that JavaScript sees holds a `Hands`, gets its calls with `controls::page_hands!(Stage, hands);`, and asks for `hands.next(seconds)` in every frame.

## The controls on the screen

A page's controls come from the scene's `scene.json`, which `wallpaper-app/INTERFACE.md` explains. They are in sections, one open at a time, and each scene has its own.

They are made for trying things out: change something, look at it, change it some more.

- While a slider is held, everything but that slider makes way for the picture.
- A tap on the picture, H, or the arrow at the right puts all of it aside. One button stays, with the control used last and how it is set, such as "Dust 80 %". It fades after eight seconds and comes back with the next touch or move of the mouse.
- That button, or H, goes back to the same section, scrolled as it was, with that control lit up for a moment. After H the arrow keys change it at once.

- The "i" next to the title opens what the scene is and how one moves in it, given with `help(...)`. Nothing of that is shown unasked, as it lies over the picture.
- Choices share a track as wide as a slider. More than five of them stay in one row that scrolls, and fades out where it goes on. With nothing else in their section, they get a grid.

To use them:

- In Rust, the class that JavaScript sees is a `Panel` (`set`, `act`, `get`, `news`) and gets its calls with `controls::page_panel!(Stage);`. The scene has the last word: the page asks it ten times a second how everything stands. So a tour that a hand has stopped, or an hour that goes on, is seen by itself.
- In the page, `panel({ about, scene, canvas, keep: keeper("a-prefix."), changed })`, then `restore()` once the scene is there and whenever it had to be made again, and `look(now)` in every frame. `rolling-dunes/web/page.js` shows how.
- The looks come from `theme` in the `scene.json`, and the font from the page.
- What is the page's own, such as sound or links to places, goes in between: see `face` in `shipping-yard/web/main.js`.

All pages have these. In the app, and in a window on a Mac, they lie over the scene in a web page, `wallpaper-app/android/panel.html`.

`hands.js` is behind the pages of the overgrown yard, the brutalist city, the rolling dunes, the archipelago, the unfinished city, the six forests, the Italian countryside and the poolrooms. The other pages have the same keys, but still listen to them with code of their own.

A change in here counts as one of every scene that uses it when pages are published, see `.github/pages/pages.py`.

Tests: `cargo test`, and `node --test tests/*.test.mjs` for the page modules. `panel.test.mjs` needs Playwright with its Chromium, and is skipped without.
