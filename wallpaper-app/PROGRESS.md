# Wallpaper app: progress

**Done:** `INTERFACE.md`, the adapter, and a test scene that draws through it on a computer (`tools/pictures.py`).

**Next:** the drawing thread (`shell/`), the Android app (`android/`), then scenes as their ports finish, archipelago first.

**Blocked:** this session's computer may not reach dl.google.com, so it has no Android NDK, SDK or emulator. The app must be built and tried where they are.

**Choices made**
- One native library per scene, so each brings its own wgpu. The shell talks to them through a small C table (`adapter/abi.rs`).
- One wallpaper service per scene, so Android's own picker lists each by name, and home and lock screen can differ.
