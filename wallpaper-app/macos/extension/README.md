# Everpane's wallpaper on a Mac

An extension that macOS itself runs and shows, on the desktop, on the lock screen and as the screen saver, and that is chosen in System Settings. The scene libraries and the drawing thread are the same as in the Android app. For macOS 27 on Apple silicon, and nothing older.

**There is no public way to do this.** The extension speaks the private protocol of `WallpaperExtensionKit`, so any update of macOS can break it. It compares what it needs with what the system has at each start, and takes no connection if something is missing.

It is part of Everpane.app: see [its README](../README.md) for how to build and install it. Then choose a scene in System Settings, under Wallpaper, in "Everpane".

## How it works

`WallpaperAgent` starts the extension as a process of its own and asks it for a surface for each place that shows the wallpaper. The extension answers with the number of a layer tree (`CAContext`), which the agent shows from then on. wgpu draws to a `CAMetalLayer` in that tree. No window is involved.

| File | What it does |
|---|---|
| `Agent.swift` | the calls of the system's protocol, and who may make them |
| `Private.swift` | makes and reads the system's private objects, and keeps Metal from holding a lock (below) |
| `Surfaces.swift` | the surfaces, each with a layer, a picture and a state of its own; when they move; snapshots |
| `Pictures.swift` | a scene, which all places that show it share, and stills of it |
| `Tiles.swift` | what there is to choose in System Settings |
| `Check.swift` | `--check` |
| `../settings` | what the app saves and the scenes go by |
| `host.h`, `../host` | the drawing thread of `shell` in C calls |

**When it moves:** on the lock screen, as the screen saver and in the preview in System Settings, at 30 frames a second unless another number was saved. It gets going over two and a half seconds, also when a display wakes, and on the desktop it slows down to a stop over as long, and then draws nothing at all (`Tempo::rest`). The same goes for low power mode and a hot Mac. Unless another was saved, the time of day is that of the clock whenever the state changes, and stands still with the picture.

**One scene for all displays:** surfaces that show the same scene share one copy of it (`Shared` in `Pictures.swift`). It is drawn once, for the display with the most pixels. The others show the same picture scaled to cover: evenly, so nothing is squished, with what sticks out cut off on both sides (`also` in `../../adapter/abi.rs`). A MacBook's own display loses about 7% at the left and at the right of a 4K picture, as it is less wide. The preview in System Settings has a small copy of its own, because it moves while the desktop rests.

**No scene at rest:** ten seconds after everything has come to rest, the scene gives one last picture, the displays fade to that, and the scene is closed with all its memory (`Player::doze`). All displays share the picture, and snapshots are made from it. When it has to move again, as on the lock screen, the scene loads out of sight and fades in over the picture, most of them after one to two seconds (below). Scenes that can hand over their moment (`Core::leave`) go on where they were; the others start afresh, so their clouds or waves are others after the fade. As the scene is still nearly at rest then, only the fade is to be seen.

**Settings:** each scene goes by what the app has saved for it (`player_settings`). The extension reads the file when it opens a scene, when a scene starts to move, and when the app says that there is something new. At rest the scene loads once more for that, out of sight, and the picture that stays fades to the new one. A file that can't be read counts as none.

**Large blocks of memory** are taken from the system and given back to it directly (`../../adapter/memory.rs`). `free` kept them, and found no use for them when the scene was loaded again: 37 MB more each time with the windy hill.

**Layers** stayed behind now and then when a scene was closed, two at a time, with 100 to 200 MB of pictures: the scene's thread has no run loop, so nothing emptied its autorelease pool before the thread ended. Now each call into a scene has a pool of its own (`Pool` in `../../adapter/metal.rs`). `--check` of `../app.sh` counts the layers.

**The scene's thread goes before work in the background** (`ahead` in `../../shell/src/player.rs`). Beside many compilers the six forests took up to half a minute to load, and about 6 s with it.

**Snapshots:** the agent asks for a still when it changes between screens. If the scene has none within a second, as while it loads, the picture of its tile is given instead, because no answer shows as a grey screen.

**Metal's lock:** on macOS 27 Metal keeps a database of the shaders that a process uses, with a lock on a file. macOS suspends the extension some minutes after the agent has let go of it, finds the lock, kills it, and the agent does not start it again. So a plain file is put where the database would go, before anything uses Metal.

## Looking at it

```sh
log stream --predicate 'subsystem == "us.alumino.everpane"'      # every call of the agent, and how many frames followed
pluginkit -mAvv -p com.apple.wallpaper                                  # every copy the system knows; an old one may be started instead of the new
killall WallpaperAgent                                                  # starts everything afresh; needed after ../install.sh if one of the scenes is the wallpaper
```

## What came out

On macOS 27.3 (26C62) with an M5, a built-in display (3420x2224) and a 4K one, on 2027-01-01, while other programs kept the Mac busy:

| Question | Answer |
|---|---|
| Does wgpu draw into a layer that another process shows? | Yes, on the desktop, the lock screen and in the preview, without changes to the scenes |
| Which clock runs? | Tried with moving stripes in plain Metal: `CAMetalDisplayLink` does once the agent shows the layer (29 ticks in the first second, for 30 asked for). On a layer that nobody shows it stops after 2. The scenes don't need it: their thread keeps its own time |
| Locked, each display with its own scene | the cube of sea 245 and 247 frames in 8 s on the two displays; the windy hill 219, and 129 in 4K |
| Moving, one scene for both | 185 of 180 frames in 6 s on both, the windy hill too (`--check`, with the Mac less busy) |
| Unlocked | 84 to 86 more frames in three seconds, then none. 0.00 s of processor time in 12 s on the desktop |
| First picture | 0.5 to 2.2 s after the agent asks, and more than 10 s the very first time, when Metal compiles the shaders. The tile's picture is there meanwhile |
| Memory in `--check`, with the sizes of two displays | see below |
| Memory as the real wallpaper, windy hill at rest on both displays | 985 MB with a scene for each, 708 MB with one for both. With the scene closed at rest 104 MB about two minutes later, as the system had not taken everything back yet, and **45 MB** some minutes after that, of which 32 MB are the picture that stays. With the rolling dunes 47 MB, three minutes after System Settings was closed. While that is open, its preview runs a scene of its own: about 550 MB and 15% of a core |
| Choosing 50 times fast | the layers and the scenes all go, and so does their memory (`--check`) |
| Locked and unlocked 8 times | no layer stays, with any scene. 120 times with the dunes: none either, and the memory levels off |
| Does the picture that stays look like the last frame? | off by 0.0 to 2.1 of 255 on average, the most with film grain, and as bright as before |
| The very first time that a scene is chosen | Metal compiles its shaders, which took up to a minute and a half for the brutalist city and the six forests on a very busy Mac. The tile's picture is there meanwhile. It keeps them, but with all twelve in turn it had to compile some again |
| A display plugged in and out 16 times | no memory stays |
| The extension dies | the agent notices, but **does not start it again**; not within 90 s. After `killall WallpaperAgent` it was back within half a second. A finished app needs something that watches for this |

Memory in `--check` on 2027-01-01, in MB:

| | A scene for each display | One for both | The same, closed at rest |
|---|---|---|---|
| Windy hill, moving | 2171 | 1265 | 1028 to 1206 |
| Windy hill, at rest | 1484 | 1008 | 156, and 202 after it has been locked |
| Cube of sea, moving | 604 | 307 | 298 to 326 |
| Cube of sea, at rest | 290 | 147 | 56, and 76 after it has been locked |

All scenes on 2027-01-02, with the same two displays and a load of about 110 from other programs. Pictures a second while moving, memory in MB, and the seconds from locking until it moves again, as the middle of 8 times with three scenes at once:

| | Pictures a second | Moving | At rest | Moves again after |
|---|---|---|---|---|
| Above the archipelago | 30 | 548 | 109 | 0.7 s |
| Brutalist city | 30 | 685 | 94 | 2.4 s |
| Cube of sea | 30 | 303 | 61 | 0.6 s |
| Strada bianca | 30 | 855 | 45 | 13.2 s |
| Poolrooms | 29 | 841 | 146 | 3.4 s |
| Rolling dunes | 30 | 817 | 172 | 3.9 s |
| Overgrown yard | 30 | 830 | 156 | 1.3 s |
| Six forests | 22 | 2327 | 178 | 6.1 s |
| Tabletop city | 30 | 1309 | 143 | 1.7 s |
| Castaway cove | 30 | 754 | 91 | 1.3 s |
| The unfinished city | 30 | 335 | 66 | 0.5 s |
| Windy hill | 30 | 1228 | 160 | 1.0 s |

"At rest" is right after, with the picture for 4K and while the system still holds on to some of it: see the 45 MB above. Strada bianca and the six forests make their land and plants on one thread each time they load, so their picture stays for long.

Not tried yet: the screen saver, changing Spaces, connecting and disconnecting a display, sleep, a return to it after 15 minutes with another wallpaper, HDR, power in watts, and a comparison by eye with the web version. Nobody has looked for grey frames in a recording either.

Still missing: something that restarts the agent if the extension dies, less memory while it moves (the windy hill takes more than a gigabyte in 4K, the six forests more than two), and a quicker start for the two slow scenes.

## Where this comes from

The protocol and the ways around its traps were worked out by [Phosphene](https://github.com/kageroumado/phosphene) (MIT), whose description of the tiles `Tiles.swift` follows, [LiveDesk2](https://github.com/gabry848/LiveDesk2), which found Metal's lock, and Keshiki, which showed that live Metal works. The last two have no license, so nothing was copied from them.
