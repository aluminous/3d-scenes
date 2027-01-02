# Everpane on a Mac

An app that holds all scenes, as on Android: pick one, look around in it, change its settings, and save them for the wallpaper. The same app brings a real wallpaper, for the desktop, the lock screen and the screen saver. For macOS 27 on Apple silicon.

There is no download. It is signed for the Mac that builds it, as there is no Apple developer account behind it, so **build it yourself**. That takes Rust and Xcode's command line tools:

```sh
macos/app.sh                     # out/app/Everpane.app, with all scenes
macos/app.sh tabletop-city       # with only some, which is quicker
macos/app.sh --check             # also tries the wallpaper's parts by themselves, without touching the wallpaper
macos/install.sh                 # puts it into ~/Applications and tells the system of the wallpaper
macos/install.sh --remove        # takes it away again
```

A copy from another Mac is stopped by Gatekeeper, and macOS may refuse its wallpaper altogether.

## The app

- **All scenes** are on the first page, with a tick on the one that is the wallpaper now. The app reads that from the system's own list (`com.apple.wallpaper/Store/Index.plist`), and never writes to it.
- **A scene** has the controls of the web pages and of the Android app. What is chosen is kept for the next time. Escape, Cmd-[ or "Scenes" lead back.
- **Save settings** (Cmd-S) is for the wallpaper: it goes by what was saved last, also on the lock screen and in the preview. If the scene is the wallpaper, it changes at once, or within seconds if the scene has to load for it. Which scene is the wallpaper is chosen in System Settings, under Wallpaper, in "Everpane".
- **Show the speed** and the **benchmark** are under "Performance". The benchmark measures in a process of its own.
- HDR is for the window only. Nobody has tried whether the system shows it in a wallpaper.
- Before anything is chosen: medium detail, 30 frames a second, and as many pixels as the chip manages, as on Android.

What is chosen lies in `~/Library/Application Support/us.alumino.everpane`: `window/<scene>.json` for the app, `wallpaper/<scene>.json` for what was saved, both with the ids of the controls (`settings/`). The extension is in a sandbox and may read only the second folder. The app tells it of something new with a Darwin notification, and it also looks whenever it starts to move, as macOS may have suspended it meanwhile.

A graphics driver that fails at ray tracing, baked light, GSR 2 or MetalFX can take the whole process along. So there is a file for as long as a scene has not drawn 300 frames with them. If it is there at the next start, they are off: in the app with a word about it, and in the wallpaper until other settings are saved.

| Folder | What it is |
|---|---|
| `src/` | the app, and the same program for the command line: `app.rs` the pages and the menu, `window.rs` a scene, `panel.rs` its controls, `bench.rs` the benchmark |
| `settings/` | a scene and what is chosen for it, for the app and the wallpaper |
| `extension/` | the wallpaper, see [its README](extension/README.md) |
| `host/` | the drawing thread, for the extension |

## The command line

The scene libraries and the drawing thread are those of the Android app, unchanged. wgpu draws through Metal into a `CAMetalLayer`, and the common controls of `../controls` lie over it.

```sh
macos/build.sh                                   # makes out/macos, with the program and one library per scene
out/macos/scenes play windy-hill                 # a window, with its speed in the title
out/macos/scenes play windy-hill desktop=1       # as wallpaper, behind the icons
out/macos/scenes play tabletop-city rays=1       # with rays; the key R and the controls switch them on and off
out/macos/scenes play tabletop-city baked=1      # with light that rays find only now and then; the key L
out/macos/scenes play tabletop-city gsr2=1       # with GSR 2; the key G
out/macos/scenes play windy-hill metalfx=1        # with MetalFX, in every scene; the key M
out/macos/scenes play shipping-yard hdr=1        # brighter than white, in the scenes that can; the key B
out/macos/scenes play windy-hill controls=0      # the scene alone
out/macos/scenes check                           # every scene in every setting, out of sight; pictures go to pictures/ where it is run
out/macos/scenes controls                        # presses every control of every scene, out of sight, and tells which do nothing
out/macos/scenes bench                           # milliseconds a frame
out/macos/scenes app                             # goes through the app out of sight, and tells what does not work
out/macos/scenes                                 # the app
out/macos/scenes help                            # what else it takes
```

`play` keeps nothing for the next start. In the window: drag or the left and right arrows look around, W A S D or the up and down arrows move, E and Q go up and down, Shift hurries, scrolling or a pinch comes closer, Space lets the scene stand still, 1 to 9 choose the place, F fills the screen. Cmd-Q or Cmd-W end it, and so does Escape once the controls are put aside. In the app Escape leads back to all scenes. It is the same as in the app and on the web, see [`controls`](../../controls/README.md). Game controllers do not work here yet.

What a Mac needs of its own: `macos/`, `adapter/metal.rs`, and the parts of `adapter/adapter.rs` marked `macos`.

## The controls

They are the ones of the web pages and of the Android app, in the same page (`android/panel.html`), in a `WKWebView` that is clear where it has nothing to show (`src/panel.rs`). `src/phone.js` stands in for the phone. The page comes with the program and loads nothing.

- A click on the scene, H or Escape puts them aside; H or the button that stays brings them back to where one was. Tab, the arrows and Space work in them.
- Whatever begins on the controls is theirs, everything else is for the scene. A key goes to the page only if it does something there, so one can still walk after a click on a button.
- Under "Performance" are also MetalFX and HDR, where a scene can do them. GSR 2 and MetalFX do the same, so one makes way for the other. So do ray tracing and baked light (`baked=1`, the key L).
- With `play`, what the options say is how the controls stand at first.
- If the web view fails, the scene goes on without the controls, and the keys still work.
- The wallpaper, `desktop=1`, has none.
- There are no bindings to WebKit among the crates; the few calls are written out. `drawsBackground`, which makes the view clear, is not in Apple's documentation, but in wide use.

## The layer

- Drawn at the display's own pixels, and as often as the screen can by default. A scene that draws fewer pixels is stretched by the layer.
- 8 bits a color, tagged as sRGB, so a screen that can show more colors does not oversaturate it.
- `format=rgb10` tries 10 bits.
- With HDR it holds half floats in extended sRGB, with extended dynamic range on. The title says how many times brighter than white the screen can be just now; that changes with its brightness, and the picture follows (`adapter/finish.rs`).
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

## MetalFX and HDR, measured on 28 December 2026

The same Mac, but most scenes took up to twice as long as two days before. It is not the scenes or the program: the ones built on 26 December are as slow now. Why the graphics chip is slower is not known. So these numbers compare with each other only. Noon, 2560 x 1600, milliseconds a frame, the middle one of three runs.

**With MetalFX**, scenes that know the way of every pixel let it put several frames together, in place of GSR 2 or their own way:

| Scene | Without: low | Medium | High | MetalFX: low | Medium | High | GSR 2: low | Medium | High |
|---|---|---|---|---|---|---|---|---|---|
| Brutalist city | 8.5 | 13.7 | 21.8 | 9.1 | 15.5 | 23.4 | 7.6 | 11.5 | 19.3 |
| Overgrown yard | 10.0 | 11.8 | 14.6 | 9.6 | 13.6 | 18.8 | | | |
| Rolling dunes | 4.5 | 7.5 | 11.3 | 10.2 | 16.2 | 18.0 | 7.3 | 10.8 | 12.2 |
| Tabletop city | 5.4 | 10.2 | 15.4 | 6.5 | 11.9 | 15.8 | 5.0 | 8.8 | 11.1 |

For all others it makes one small picture larger:

| Scene | Without: low | Medium | High | MetalFX: low | Medium | High |
|---|---|---|---|---|---|---|
| Archipelago | 6.0 | 11.0 | 20.3 | 8.0 | 12.9 | 21.6 |
| Cube of sea | 4.3 | 6.5 | 8.8 | 6.9 | 8.3 | 9.2 |
| Six forests | 11.6 | 20.1 | 36.6 | 10.9 | 20.1 | 32.9 |
| Unfinished city | 5.4 | 7.1 | 11.9 | 7.0 | 8.8 | 10.6 |
| Windy hill | 6.3 | 10.8 | 17.1 | 8.1 | 9.4 | 12.7 |

- MetalFX itself takes a few milliseconds here, so it only pays where drawing is dear: with rays in the tabletop city (26 ms instead of 36 at high quality, one run), in the windy hill and, a little, in the six forests and the unfinished city at high quality.
- GSR 2 is quicker than MetalFX in all three scenes that have both.
- At low and medium quality the dunes and the tabletop city show more pixels with either of them than without, which is part of what it costs.

**With HDR** a frame takes up to about a millisecond longer (one run). The brightest spot, where 1 is white in extended sRGB, 1.82 is four times as much light, and the screen is taken to manage that (`check hdr=1 headroom=4`):

| Scene | By day | Evening or night |
|---|---|---|
| Archipelago | 1.1 to 1.5 | 1.8 |
| Brutalist city | below 1 | 1.2, at night 1.8 |
| Cube of sea | 1.1 to 1.4 | |
| Overgrown yard | 1.5 to 1.8 | |
| Rolling dunes | below 1, but 1.5 with the sun in view | |
| Six forests | up to 1.0 | 1.3, at night 1.6 |
| Tabletop city | 1.0 | up to 1.2 |

The windy hill and the unfinished city are ink on paper, and nothing in them is brighter than that. They can't be played with `hdr=1`.

`check metalfx=1`, `hdr=1` and both, by themselves and with rays, went through every scene without an error or an empty picture. Without them the pictures are those from before.

## Not done

- **Seen on a screen.** The display was asleep, so colors on the glass, evenness of motion and `desktop=1` are untested. The window itself has run all the same: 60 frames a second at 2560 x 1600, and with rays 60 in the brutalist city and 54 to 58 in the tabletop city.
- **Pace from the display.** The drawing thread counts time by itself, as on Android. `CADisplayLink` would say when the next picture is due, which matters at 120 Hz and with a changing rate.
- **MetalFX and HDR on a lit screen.** The display was locked when they were made: nobody has seen them in a window, nor how the picture follows the brightness of the screen.
- **The controls on a lit screen.** `scenes controls` presses all of them, and a drag on a slider, clicks and keys have gone through a real window, but with the screen locked. Nobody has seen them over a scene yet, nor measured whether a clear view over the layer costs anything.
- **More colors.** For the wide colors of a Mac's screen, each scene has to end its frame differently: P3 instead of sRGB.
- Heat and battery over hours, other Macs, and several screens at once.
