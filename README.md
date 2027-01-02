<p align="center"><img src="wallpaper-app/brand/banner.png" alt="Everpane. One window, every hour."></p>

# Everpane

A collection of 3D scenes, drawn live: islands from above the clouds, a city in pencil, a sea of sand, an endless maze of pools. Look around in them in your browser, or have one as a live wallpaper.

### [▶ Open the scenes in your browser](https://aluminous.github.io/everpane/)

They need WebGPU, which a current Chrome, Edge or Safari has on most computers and phones. Pick a picture to go straight to a scene:

<table>
<tr>
<td width="25%" align="center"><a href="https://aluminous.github.io/everpane/archipelago/"><img src="archipelago/wallpaper/thumb.webp" alt="Above the archipelago"><br>Above the archipelago</a></td>
<td width="25%" align="center"><a href="https://aluminous.github.io/everpane/italian-countryside/"><img src="italian-countryside/wallpaper/thumb.webp" alt="Strada bianca"><br>Strada bianca</a></td>
<td width="25%" align="center"><a href="https://aluminous.github.io/everpane/tropical-seaside/"><img src="tropical-seaside/wallpaper/thumb.webp" alt="Castaway cove"><br>Castaway cove</a></td>
<td width="25%" align="center"><a href="https://aluminous.github.io/everpane/tabletop-city/"><img src="tabletop-city/wallpaper/thumb.webp" alt="Tabletop city"><br>Tabletop city</a></td>
</tr>
<tr>
<td width="25%" align="center"><a href="https://aluminous.github.io/everpane/cube-of-sea/"><img src="cube-of-sea/wallpaper/thumb.webp" alt="Cube of sea"><br>Cube of sea</a></td>
<td width="25%" align="center"><a href="https://aluminous.github.io/everpane/brutalist-city/"><img src="brutalist-city/wallpaper/thumb.webp" alt="Brutalist city"><br>Brutalist city</a></td>
<td width="25%" align="center"><a href="https://aluminous.github.io/everpane/six-forests/"><img src="six-forests/wallpaper/thumb.webp" alt="Six forests"><br>Six forests</a></td>
<td width="25%" align="center"><a href="https://aluminous.github.io/everpane/unfinished-city/"><img src="unfinished-city/wallpaper/thumb.webp" alt="The unfinished city"><br>The unfinished city</a></td>
</tr>
<tr>
<td width="25%" align="center"><a href="https://aluminous.github.io/everpane/rolling-dunes/"><img src="rolling-dunes/wallpaper/thumb.webp" alt="Rolling dunes"><br>Rolling dunes</a></td>
<td width="25%" align="center"><a href="https://aluminous.github.io/everpane/poolrooms/"><img src="poolrooms/wallpaper/thumb.webp" alt="Poolrooms"><br>Poolrooms</a></td>
<td width="25%" align="center"><a href="https://aluminous.github.io/everpane/shipping-yard/"><img src="shipping-yard/wallpaper/thumb.webp" alt="Overgrown yard"><br>Overgrown yard</a></td>
<td width="25%" align="center"><a href="https://aluminous.github.io/everpane/windy-hill/"><img src="windy-hill/wallpaper/thumb.webp" alt="Windy hill"><br>Windy hill</a></td>
</tr>
</table>

## Where it runs

| | |
|---|---|
| **Web** | [Every scene has a page of its own](https://aluminous.github.io/everpane/), with its settings and the same controls for mouse, keyboard, touch and game controller. |
| **Android** | Live wallpapers for the home and lock screen, which follow the time of day and the tilt of the phone. For Android 11 or later with Vulkan 1.1. It is being tested and not on Google Play yet; [it can be built from here](wallpaper-app/README.md). |
| **Mac** | An app with all scenes in a window, and as the wallpaper, lock screen and screen saver, for macOS 27 on Apple silicon. There is no download: [build it from here](wallpaper-app/macos/README.md). |

## How it is made

The scenes are written in Rust on [wgpu](https://wgpu.rs), with shaders in WGSL. There is no game engine: each scene has a renderer of its own, made for what it shows.

- **One core, many places.** A scene is a library that draws into whatever it is given. Thin shells carry it to a web page, to Android, to a Mac, and to a tool that writes pictures without a window.
- **Generated, not loaded.** Land, plants, buildings and weather are worked out by code. Most scenes come without a single image or model; [Strada bianca](italian-countryside/README.md) and the [six forests](six-forests/README.md) take the surfaces of bark, leaves and stones from free scans.
- **Made for phones, too.** Scenes trade resolution and detail for a steady frame rate. Some can use Snapdragon GSR 2, ray tracing and HDR, and MetalFX on a Mac.

Some places to start reading:

- [Rolling dunes](rolling-dunes/PLAN.md): dunes grown by a simulation of wind, and the physics behind it
- [The unfinished city](unfinished-city/README.md): a whole city in pencil, drawn afresh for every frame
- [Poolrooms](poolrooms/README.md): a maze that is planned, built and lit while one walks through it
- [Tabletop city](tabletop-city/README.md): traffic and people seen through a tilt-shift lens
- [Brutalist city](brutalist-city/README.md): an endless avenue, built without any pictures or models

## Build a scene

A scene's web page needs Rust with the target `wasm32-unknown-unknown`, `wasm-bindgen` and `wasm-opt`; [`shared/web/wasm.sh`](shared/web/wasm.sh) says which version of `wasm-bindgen`.

```sh
windy-hill/web/build.sh /tmp/windy-hill
python3 -m http.server -d /tmp/windy-hill    # then open http://localhost:8000
```

The other scenes are built the same way or nearly so; [`scenes.json`](.github/pages/scenes.json) has the command for each. To see what a change does without a browser, or without a graphics card, every scene has a [tool that writes pictures](shared/headless/README.md).

## What is where

| Folder | |
|---|---|
| `archipelago`, `windy-hill`, … | One folder for each scene, with a README or notes on how it works |
| [`wallpaper-app`](wallpaper-app/README.md) | The wallpapers for Android and the Mac |
| [`controls`](controls/README.md) | How one moves in the scenes, and how they keep their pace; the same everywhere |
| [`metalfx`](metalfx/README.md) | Apple's upscaling for wgpu, and what it takes to go beyond white on a bright screen |
| [`shared`](shared/README.md) | What builds and tests the scenes |

Pushes to `main` publish the web pages, and only build the scenes that changed. A pull request builds them without publishing. A new scene needs a line in `.github/pages/scenes.json`, the command that puts its page into `$OUT`, and a picture in the table above. To build a scene again without a change, run the workflow "Pages" by hand and name it.

## License

[MIT](LICENSE), but for the parts that others made. They keep their own licenses:

- Snapdragon Game Super Resolution 2, in the [brutalist city](brutalist-city/core/src/shaders/gsr2-license.txt), the [tabletop city](tabletop-city/core/src/shaders/lens/gsr2-license.txt) and the [rolling dunes](rolling-dunes/core/src/shaders/gsr2-license.txt): BSD 3-Clause
- Scans in [Strada bianca](italian-countryside/assets/CREDITS.txt) and the [six forests](six-forests/assets/CREDITS.txt), from Poly Haven and ambientCG: CC0
- [Fonts in the overgrown yard](shipping-yard/assets/fonts): SIL Open Font License and Apache 2.0
