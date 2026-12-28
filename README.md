# 3d-scenes

A monorepo of 3D scene projects. Each scene lives in its own top-level subdirectory. `controls` holds what they share: how one moves in them, and how they keep pace with the graphics card. `metalfx` is Apple's way to make large pictures of small ones, and what a scene needs to go beyond white on a bright screen. `shared` holds what builds and tests them: the step that makes a web page's engine, and a graphics device without a window for the tools that draw pictures. `wallpaper-app` shows them on Android and on a Mac.

## Web pages

Pushes to `main` publish the scenes at https://aluminous.github.io/3d-scenes/. Only scenes whose files, or the shared ones they are built with, changed since they were last published are built; the rest stay as they are. A pull request builds its changed scenes without publishing them.

A new scene needs a line in `.github/pages/scenes.json`: the command that puts its page into `$OUT`. To build a scene again without a change, run the workflow "Pages" by hand and name it.
