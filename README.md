# 3d-scenes

A monorepo of 3D scene projects. Each scene lives in its own top-level subdirectory.

## Web pages

Pushes to `main` publish the scenes at https://aluminous.github.io/3d-scenes/. Only scenes whose files changed since they were last published are built; the rest stay as they are. A pull request builds its changed scenes without publishing them.

A new scene needs a line in `.github/pages/scenes.json`: the command that puts its page into `$OUT`. To build a scene again without a change, run the workflow "Pages" by hand and name it.
