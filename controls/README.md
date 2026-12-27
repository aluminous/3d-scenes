# Controls

What the scenes share: how one moves in them, and how they keep pace with the graphics card. It is the same on the web, in the Android app and on a Mac, because all three use this code. No dependencies, and no knowledge of a browser, a phone or a graphics card.

- `src/hands.rs` takes in fingers, mouse, wheel, keys and game controllers, and gives out `Moves` once per frame: walk, turn, rise, come closer, tap.
- `src/beat.rs` picks the pictures of the screen that get a frame, for 30 or 60 a second or as many as the screen shows.
- `src/pace.rs` trades resolution and detail for a steady frame rate, or keeps to a resolution that somebody chose.
- `web/hands.js` hangs the first of these on a page. The build scripts of the pages that use it copy it along.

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

What "move" means is up to the scene. One walks in the yard, on the hill and in the forests, flies in the unfinished city, changes the pace along the avenue of the brutalist city, walks or flies over the rolling dunes, slides over the tabletop city, and steers the yacht in the cube.

## Use it in a scene

The core takes a `Moves` and does with it what suits it. `moves.on` is 0 behind the icons of a home screen, where the scene only plays. While nobody does anything (`!moves.busy()`), it may play by itself; nothing may fight a hand.

- In the app, `Input.moves` brings them (see `wallpaper-app/INTERFACE.md`).
- On a page, the class that JavaScript sees holds a `Hands`, gets its calls with `controls::page_hands!(Stage, hands);`, and asks for `hands.next(seconds)` in every frame.

So far the pages of the overgrown yard, the brutalist city and the rolling dunes do that. The other pages have the same keys, but still listen to them with code of their own.

A change in here counts as one of every scene that uses it when pages are published, see `.github/pages/pages.py`.

Tests: `cargo test`, and `node --test tests/hands.test.mjs` for the page module.
