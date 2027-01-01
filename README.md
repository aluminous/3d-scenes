<p align="center"><img src="wallpaper-app/brand/banner.png" alt="Everpane. One window, every hour."></p>

# Everpane

Live 3D scenes for the home and lock screen of an Android phone. Nothing is a video: each scene is drawn as you look at it. In most of them the light follows the time of day, and the view shifts as the phone tilts. The same scenes play in a browser, too.

**[Look around in a browser](https://aluminous.github.io/3d-scenes/)** · [The app](wallpaper-app/README.md) · [Privacy policy](https://aluminous.github.io/3d-scenes/everpane/privacy/)

<table>
<tr>
<td width="25%" align="center"><a href="https://aluminous.github.io/3d-scenes/archipelago/"><img src="archipelago/wallpaper/thumb.webp" alt="Above the archipelago"><br>Above the archipelago</a></td>
<td width="25%" align="center"><a href="https://aluminous.github.io/3d-scenes/italian-countryside/"><img src="italian-countryside/wallpaper/thumb.webp" alt="Strada bianca"><br>Strada bianca</a></td>
<td width="25%" align="center"><a href="https://aluminous.github.io/3d-scenes/tropical-seaside/"><img src="tropical-seaside/wallpaper/thumb.webp" alt="Castaway cove"><br>Castaway cove</a></td>
<td width="25%" align="center"><a href="https://aluminous.github.io/3d-scenes/tabletop-city/"><img src="tabletop-city/wallpaper/thumb.webp" alt="Tabletop city"><br>Tabletop city</a></td>
</tr>
<tr>
<td width="25%" align="center"><a href="https://aluminous.github.io/3d-scenes/cube-of-sea/"><img src="cube-of-sea/wallpaper/thumb.webp" alt="Cube of sea"><br>Cube of sea</a></td>
<td width="25%" align="center"><a href="https://aluminous.github.io/3d-scenes/brutalist-city/"><img src="brutalist-city/wallpaper/thumb.webp" alt="Brutalist city"><br>Brutalist city</a></td>
<td width="25%" align="center"><a href="https://aluminous.github.io/3d-scenes/six-forests/"><img src="six-forests/wallpaper/thumb.webp" alt="Six forests"><br>Six forests</a></td>
<td width="25%" align="center"><a href="https://aluminous.github.io/3d-scenes/unfinished-city/"><img src="unfinished-city/wallpaper/thumb.webp" alt="The unfinished city"><br>The unfinished city</a></td>
</tr>
<tr>
<td width="25%" align="center"><a href="https://aluminous.github.io/3d-scenes/rolling-dunes/"><img src="rolling-dunes/wallpaper/thumb.webp" alt="Rolling dunes"><br>Rolling dunes</a></td>
<td width="25%" align="center"><a href="https://aluminous.github.io/3d-scenes/poolrooms/"><img src="poolrooms/wallpaper/thumb.webp" alt="Poolrooms"><br>Poolrooms</a></td>
<td width="25%" align="center"><a href="https://aluminous.github.io/3d-scenes/shipping-yard/"><img src="shipping-yard/wallpaper/thumb.webp" alt="Overgrown yard"><br>Overgrown yard</a></td>
<td width="25%" align="center"><a href="https://aluminous.github.io/3d-scenes/windy-hill/"><img src="windy-hill/wallpaper/thumb.webp" alt="Windy hill"><br>Windy hill</a></td>
</tr>
</table>

## In this repository

Each scene lives in its own top-level folder. `controls` holds what they share: how one moves in them, and how they keep pace with the graphics card. `metalfx` is Apple's way to make large pictures of small ones, and what a scene needs to go beyond white on a bright screen. `shared` holds what builds and tests them: the step that makes a web page's engine, and a graphics device without a window for the tools that draw pictures. `wallpaper-app` shows them on Android and on a Mac.

## Drawing without a window

Every scene has a tool that writes pictures without a window, a browser or a graphics card, to see what a change does. [shared/headless/README.md](shared/headless/README.md) has the setup, a command for each scene, and what to expect of a software driver.

## Web pages

Pushes to `main` publish the scenes at https://aluminous.github.io/3d-scenes/. Only scenes whose files, or the shared ones they are built with, changed since they were last published are built; the rest stay as they are. A pull request builds its changed scenes without publishing them.

A new scene needs a line in `.github/pages/scenes.json`: the command that puts its page into `$OUT`. It gets a picture in the table above as well. To build a scene again without a change, run the workflow "Pages" by hand and name it.
