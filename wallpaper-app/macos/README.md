# The scenes on a Mac

A trial: the scene libraries and the drawing thread of the Android app, unchanged, in a small AppKit program. wgpu draws through Metal into a `CAMetalLayer`. There are no settings screens and no app bundle, and nothing is signed.

```sh
macos/build.sh                                   # makes out/macos, with the program and one library per scene
out/macos/scenes play windy-hill                 # a window, with its speed in the title
out/macos/scenes play windy-hill desktop=1       # as wallpaper, behind the icons
out/macos/scenes play tabletop-city rays=1       # with rays; the box in the title bar and the key R switch them on and off
out/macos/scenes play tabletop-city gsr2=1       # with GSR 2; its box and the key G do the same
out/macos/scenes check                           # every scene in every setting, out of sight; pictures go to pictures/ where it is run
out/macos/scenes bench                           # milliseconds a frame
out/macos/scenes                                 # what else it takes
```

In the window: drag or the left and right arrows look around, W A S D or the up and down arrows move, E and Q go up and down, Shift hurries, scrolling or a pinch comes closer, Space lets the scene stand still, 1 to 9 choose the place, F fills the screen. Escape, Cmd-Q or Cmd-W end it. It is the same as in the app and on the web, see [`controls`](../../controls/README.md). Game controllers do not work here yet.

What a Mac needs of its own: `macos/`, `adapter/metal.rs`, and the parts of `adapter/adapter.rs` marked `macos`.

## The layer

- Drawn at the display's own pixels, and as often as the screen can by default. A scene that draws fewer pixels is stretched by the layer.
- 8 bits a color, tagged as sRGB, so a screen that can show more colors does not oversaturate it.
- `format=rgb10` and `format=half` try 10 bits and half floats, the second one in extended sRGB with extended dynamic range on.
- While the window is hidden or the display sleeps, nothing is drawn.

## Measured on 26 December 2026

Apple M5 with 10 graphics cores, macOS 27.3, wgpu 31.0.1.

**Every scene runs**: 128 combinations of quality, time of day and setting, in each of the three formats, without an error or an empty picture. So do both cities with rays, with GSR 2 and with both, at every quality by day and at night.

`bench` at 2560 x 1600, out of sight, noon. Scenes choose how many pixels to draw, so rows do not compare with each other.

| Scene | Low, ms | Medium, ms | High, ms | High, fps | High, drawn at |
|---|---|---|---|---|---|
| Archipelago | 7.7 | 12.6 | 19.2 | 52 | 1833 x 1146 |
| Brutalist city | 6.1 | 6.4 | 9.9 | 101 | 2560 x 1600 |
| Cube of sea | 1.7 | 2.8 | 4.6 | 219 | 2191 x 1369 |
| Overgrown yard | 4.6 | 5.8 | 7.8 | 129 | 2560 x 1600 |
| Six forests | 5.4 | 11.3 | 19.3 | 52 | 2560 x 1600 |
| Tabletop city | 2.9 | 5.3 | 7.7 | 130 | 2560 x 1600 |
| Unfinished city | 3.6 | 5.1 | 7.1 | 141 | 2040 x 1275 |
| Windy hill | 3.3 | 5.8 | 9.4 | 107 | 2560 x 1600 |

**With rays**, the same way, in milliseconds a frame. They bring true reflections, shadows of lamps and light from all sides; the READMEs of both cities say more.

| Scene | Low, ms | Medium, ms | High, ms | High, fps |
|---|---|---|---|---|
| Brutalist city, noon | 7.4 | 9.7 | 13.4 | 75 |
| Brutalist city, 10 in the evening | 7.8 | 10.6 | 13.2 | 76 |
| Tabletop city, noon | 6.4 | 11.4 | 17.6 | 57 |
| Tabletop city, 10 in the evening | 6.6 | 11.9 | 18.3 | 55 |

**With GSR 2**, both cities draw fewer pixels than they show and fill in the others (their READMEs say more). Noon, in milliseconds a frame:

| Scene | Low | Medium | High | With rays: low | Medium | High |
|---|---|---|---|---|---|---|
| Brutalist city without it, as it fills in pixels its own way | 6.1 | 6.4 | 9.9 | 7.4 | 9.8 | 13.5 |
| Brutalist city with it | 5.6 | 5.6 | 9.2 | 7.0 | 8.8 | 12.1 |
| Tabletop city without it, as it draws every pixel | 2.9 | 5.3 | 7.7 | 6.4 | 11.4 | 17.6 |
| Tabletop city with it | 2.8 | 4.4 | 5.6 | 4.8 | 7.8 | 10.6 |

- Pictures come out a little softer with GSR 2, but in the tabletop city without stairs at the edges. At low and medium quality that city also shows a fifth more pixels along each edge.
- With rays and GSR 2 off, the pictures of both cities are those from before they could do either.
- The very first start of a scene takes 1 to 16 s (six forests the longest) while Metal compiles its shaders. It keeps them: archipelago then took 0.2 s instead of 2.4.
- 10 bits and half floats cost nothing that could be measured (windy hill, overgrown yard).
- Of what the scenes hand over as half floats, almost nothing is brighter than white: 1.46 at most in the six forests, 1.14 in the archipelago, 1.00 elsewhere. They squeeze all light into the range of an ordinary screen first.

## Not done

- **Seen on a screen.** The display was asleep, so colors on the glass, evenness of motion and `desktop=1` are untested. The window itself has run all the same: 60 frames a second at 2560 x 1600, and with rays 60 in the brutalist city and 54 to 58 in the tabletop city.
- **Pace from the display.** The drawing thread counts time by itself, as on Android. `CADisplayLink` would say when the next picture is due, which matters at 120 Hz and with a changing rate.
- **More colors and light.** For the wide colors and the brightness of a Mac's screen, each scene has to end its frame differently: P3 or extended range instead of sRGB.
- Castaway cove, which has no scene library for the app yet.
- Heat and battery over hours, other Macs, and several screens at once.
