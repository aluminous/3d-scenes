# The scenes as a real wallpaper on a Mac

A trial: an extension that macOS itself runs and shows, on the desktop, on the lock screen and as the screen saver, and that is chosen in System Settings. The scene libraries and the drawing thread are the same as in the Android app. For macOS 27 on Apple silicon, and nothing older.

**There is no public way to do this.** The extension speaks the private protocol of `WallpaperExtensionKit`, so any update of macOS can break it. It compares what it needs with what the system has at each start, and takes no connection if something is missing.

```sh
macos/extension/build.sh                     # out/extension/Scenes trial.app, with the windy hill and the cube of sea
macos/extension/build.sh tabletop-city       # with others
macos/extension/build.sh --check             # also tries its parts by themselves, without touching the wallpaper
macos/extension/install.sh                   # puts it into ~/Applications and tells the system
macos/extension/install.sh --remove          # takes it away again
```

Then choose a scene in System Settings, under Wallpaper, in "3D scenes (trial)".

## How it works

`WallpaperAgent` starts the extension as a process of its own and asks it for a surface for each place that shows the wallpaper. The extension answers with the number of a layer tree (`CAContext`), which the agent shows from then on. wgpu draws to a `CAMetalLayer` in that tree. No window is involved.

| File | What it does |
|---|---|
| `Agent.swift` | the calls of the system's protocol, and who may make them |
| `Private.swift` | makes and reads the system's private objects, and keeps Metal from holding a lock (below) |
| `Surfaces.swift` | the surfaces, each with a layer, a picture and a state of its own; when they move; snapshots |
| `Pictures.swift` | a scene, or moving stripes in plain Metal, which tell a fault of the hosting from one in wgpu |
| `Tiles.swift` | what there is to choose in System Settings |
| `Check.swift` | `--check` |
| `host.h`, `../host` | the drawing thread of `shell` in C calls |

**When it moves:** on the lock screen, as the screen saver and in the preview in System Settings, at 30 frames a second. On the desktop it slows down to a stop over two and a half seconds, and then draws nothing at all (`Tempo::rest`). The same goes for low power mode and a hot Mac. The time of day is that of the clock whenever the state changes, and stands still with the picture.

**One scene for all displays:** surfaces that show the same scene share one copy of it (`Shared` in `Pictures.swift`). It is drawn once, for the display with the most pixels. The others get a copy of that picture, cut to their shape (`also` in `../../adapter/abi.rs`). So a MacBook's own display shows a little less at the left and right than it would alone, as a 4K one is wider. The preview in System Settings has a small copy of its own, because it moves while the desktop rests.

**Snapshots:** the agent asks for a still when it changes between screens. If the scene has none within a second, as while it loads, the picture of its tile is given instead, because no answer shows as a grey screen.

**Metal's lock:** on macOS 27 Metal keeps a database of the shaders that a process uses, with a lock on a file. macOS suspends the extension some minutes after the agent has let go of it, finds the lock, kills it, and the agent does not start it again. So a plain file is put where the database would go, before anything uses Metal.

## Looking at it

```sh
log stream --predicate 'subsystem == "us.alumino.everpane.trial"'      # every call of the agent, and how many frames followed
pluginkit -mAvv -p com.apple.wallpaper                                  # every copy the system knows; an old one may be started instead of the new
killall WallpaperAgent                                                  # starts everything afresh; needed after install.sh if one of the scenes is the wallpaper
```

## What came out

On macOS 27.3 (26C62) with an M5, a built-in display (3420x2224) and a 4K one, on 2027-01-01, while other programs kept the Mac busy:

| Question | Answer |
|---|---|
| Does wgpu draw into a layer that another process shows? | Yes, on the desktop, the lock screen and in the preview, without changes to the scenes |
| Which clock runs? | `CAMetalDisplayLink` does once the agent shows the layer (29 ticks in the first second, for 30 asked for). On a layer that nobody shows it stops after 2. The scenes don't need it: their thread keeps its own time |
| Locked, each display with its own scene | the cube of sea 245 and 247 frames in 8 s on the two displays; the windy hill 219, and 129 in 4K |
| Moving, one scene for both | 185 of 180 frames in 6 s on both, the windy hill too (`--check`, with the Mac less busy) |
| Unlocked | 84 to 86 more frames in three seconds, then none. 0.00 s of processor time in 12 s on the desktop |
| First picture | 0.5 to 2.2 s after the agent asks, and more than 10 s the very first time, when Metal compiles the shaders. The tile's picture is there meanwhile |
| Memory in `--check`, with the sizes of two displays | the windy hill 2171 MB in motion and 1484 MB at rest when each display had its own scene, 1265 and 1008 MB with one for both; the cube of sea 604 and 290 MB, now 307 and 147 MB |
| Memory as the real wallpaper, windy hill at rest on both displays | 985 MB with a scene for each, 708 MB with one for both, just after the start |
| Choosing 50 times fast | the layers and the scenes all go (`--check`). Each time a scene is loaded, 7 to 15 MB stay, for a reason not found yet; 50 fast choices of the same scene load it once |
| A display plugged in and out 16 times | no memory stays |
| The extension dies | the agent notices, but **does not start it again**; not within 90 s. After `killall WallpaperAgent` it was back within half a second. A finished app needs something that watches for this |

Not tried yet: the screen saver, changing Spaces, connecting and disconnecting a display, sleep, a return to it after 15 minutes with another wallpaper, HDR, power in watts, and a comparison by eye with the web version. Nobody has looked for grey frames in a recording either.

What a real app would need next: still less memory (the windy hill alone takes most of a gigabyte in 4K), something that restarts the agent, and a signature that other Macs accept.

## Where this comes from

The protocol and the ways around its traps were worked out by [Phosphene](https://github.com/kageroumado/phosphene) (MIT), whose description of the tiles `Tiles.swift` follows, [LiveDesk2](https://github.com/gabry848/LiveDesk2), which found Metal's lock, and Keshiki, which showed that live Metal works. The last two have no license, so nothing was copied from them.
