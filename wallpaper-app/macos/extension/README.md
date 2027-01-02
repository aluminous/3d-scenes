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

**One scene for all displays:** surfaces that show the same scene share one copy of it (`Shared` in `Pictures.swift`). It is drawn once, for the display with the most pixels. The others show the same picture scaled to cover: evenly, so nothing is squished, with what sticks out cut off on both sides (`also` in `../../adapter/abi.rs`). A MacBook's own display loses about 7% at the left and at the right of a 4K picture, as it is less wide. The preview in System Settings has a small copy of its own, because it moves while the desktop rests.

**No scene at rest:** ten seconds after everything has come to rest, the scene gives one last picture, the displays fade to that, and the scene is closed with all its memory (`Player::doze`). All displays share the picture, and snapshots are made from it. When it has to move again, as on the lock screen, the scene loads out of sight and fades in over the picture after about a second. Scenes that can hand over their moment (`Core::leave`) go on where they were; the windy hill and the cube of sea can't yet, so their clouds and waves are others after the fade.

**Large blocks of memory** are taken from the system and given back to it directly (`../../adapter/memory.rs`). `free` kept them, and found no use for them when the scene was loaded again: 37 MB more each time with the windy hill.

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
| Memory in `--check`, with the sizes of two displays | see below |
| Memory as the real wallpaper, windy hill at rest on both displays | 985 MB with a scene for each, 708 MB with one for both. Not measured yet with the scene closed at rest |
| Choosing 50 times fast | the layers and the scenes all go, and so does their memory (`--check`) |
| Locked and unlocked 8 times | 0 to 8 MB more at the end (`--check`) |
| The scene comes back after a rest | 0.6 to 2.2 s until the windy hill moves, 0.2 to 0.5 s for the cube of sea, in `--check` on a busy Mac. The picture stays meanwhile |
| Does the picture that stays look like the last frame? | off by 0.2 (windy hill) and 0.6 (cube of sea) of 255 on average |
| A display plugged in and out 16 times | no memory stays |
| The extension dies | the agent notices, but **does not start it again**; not within 90 s. After `killall WallpaperAgent` it was back within half a second. A finished app needs something that watches for this |

Memory in `--check`, in MB:

| | A scene for each display | One for both | The same, closed at rest |
|---|---|---|---|
| Windy hill, moving | 2171 | 1265 | 1028 to 1206 |
| Windy hill, at rest | 1484 | 1008 | 156, and 202 after it has been locked |
| Cube of sea, moving | 604 | 307 | 298 to 326 |
| Cube of sea, at rest | 290 | 147 | 56, and 76 after it has been locked |

As the real wallpaper on the same two displays, the windy hill took 104 MB at rest, after the scene had been loaded and closed three times, 32 MB of that for the picture that stays. Before the scene was closed at rest it was 708 MB. The most that it took at any moment, the preview in System Settings included, was 1482 MB.

Not tried yet: the screen saver, changing Spaces, connecting and disconnecting a display, sleep, a return to it after 15 minutes with another wallpaper, HDR, power in watts, and a comparison by eye with the web version. Nobody has looked for grey frames in a recording either.

What a real app would need next: something that restarts the agent, a signature that other Macs accept, and less memory while it moves (the windy hill takes more than a gigabyte in 4K).

## Where this comes from

The protocol and the ways around its traps were worked out by [Phosphene](https://github.com/kageroumado/phosphene) (MIT), whose description of the tiles `Tiles.swift` follows, [LiveDesk2](https://github.com/gabry848/LiveDesk2), which found Metal's lock, and Keshiki, which showed that live Metal works. The last two have no license, so nothing was copied from them.
