# The shared wallpaper app in the emulator

Results for `wallpaper-app/`. Emulators: Android 14 and Android 17 (the phone it is meant for runs 17), x86_64, no hardware speed-up, drawn by a software renderer. So they show whether things work, not how fast they are.

Versions tried on Android 14: e5e17b3 with every scene opened but the archipelago, whose code had not changed since 702134a, and the tabletop city set as wallpaper; 1dda70c with all seven checks; 8a5fd80 with the settings in landscape, the cube of sea, the overgrown yard and setting the cube as wallpaper; earlier 9aff797, 3746424 and c659e38.

On Android 17: e5e17b3 with the settings panel, upright and turned, and the tabletop city's page: right. 702134a: the picker, the settings panel, the brutalist city's page, turning the screen, Android's preview, setting the archipelago as wallpaper, home screen and lock screen all work. Behind another app it takes no processor time: none in 20 s, against 21 s while it shows. Tilting, the gear and changing settings were only tried on 14. The app targets Android 16, which 17 accepts as it is.

| | Check | Result |
|---|---|---|
| 1 | Picker, a card per scene, opens the scene | works |
| 2 | Settings change the picture (since e9f0b29 they are in a drawer, see below) | works: squalls, islands, time of day, hour, detail |
| 3 | Set as wallpaper, home and lock screen, tick | works on both; the tick is on the right card |
| 4 | Gear in Android's preview opens the scene page | works, opened the page of the right scene |
| 5 | No processor time behind another app | works: 0.01 s in 20 s, for six drawing threads |
| 6 | Tilting the phone tips the water | works in the test scene on the home screen, to the lower side both ways, and level again after |
| 7 | Rotation, and leaving while it loads | works: left twice within seconds while the archipelago loaded, came back, turned to landscape and back |

Installing a new version over the old one also keeps the wallpaper: it came back by itself.

All scenes draw on their pages, the heavier ones after one to three minutes of loading on this slow renderer. The test scene, the archipelago, the cube of sea and the tabletop city were also set as wallpaper.

The tabletop city (e5e17b3): place and look change the picture, a tap hides the settings, it comes up on the home screen, and behind another app the app takes no processor time (none in 20 s, against 21 s while it shows). With the first picture so slow here, the home screen showed the scene's color for a few minutes first, as it should. Between the loading color and the first picture a page can be black for a while. That comes from the emulator: its log says it gives up waiting for the first, very slow picture and shows it unfinished.

## Drawer, speed display and benchmark (e9f0b29)

- Drawer, on Android 14 and looked at on 17: it closes with a pull on the handle, a tap on the handle, or a pull on the settings when they are at their top; a small pull springs back. The icon opens it by tap and by pull. A tap on the scene does nothing. A second tap while it still slides does not reach "Set as wallpaper".
- **Show the speed**, on 14: frames a second, longest gap, the graphics chip's own time, processor time and size.
- **Benchmark**, on 14 with the test scene and on 17 with the overgrown yard (detail levels): all turns done, result shown.
- On 17: leaving a running benchmark ends it after the turn it is in. The drawer opens and closes on its side as well (landscape).
- **Every scene**, on a computer with Vulkan's validation layer: all 18 turns, no error, and memory stays level on the way back.
- **Every scene** on 17: the emulator itself stops at the overgrown yard, the fourth scene, each of the three times. The crash file shows a null pointer inside its software graphics driver (`libvk_swiftshader.so`). The yard alone gets through there, and the same driver gets through the yard and all scenes after it on a computer. So the scenes from the six forests on have not been measured on Android.

## Kept shaders, and a driver that refuses one (3d36c2f, on Android 17)

A scratch copy with a pretend driver that refuses the test scene's shader on request:

- Refused twice: the page names the shader and the error, instead of only "The graphics device did not start.", and the file with compiled shaders is gone.
- Refused once: the scene plays, with the shader as it is, and the log says so.
- Before and after: it plays, and the file is there in the code cache. This driver keeps next to nothing in it (116 bytes), so the time it saves cannot be measured here.

- The archipelago was that phone's wallpaper then and has a shader of the same name. It ended with a crash while loading, as wgpu's leftovers cannot be read, and its note gave only that. The note now starts with the refusal (checked on a computer).

Since then a refused shader only leaves out what it draws, and the page says which one it is. Tried on a computer with the brutalist city without its `stones`, under the validation layer: no complaint.

The app as it is: the brutalist city (its shaders for appearing stretches split) and the archipelago play on their pages, with no complaint in the log.

## Findings

- Settings panel on Android 17: it covered 63% of the screen there and 53% on 14. Fixed in 1cc8aa8 and looked at again on e5e17b3: 53% on both, and right in landscape.
- Settings panel in landscape: it was squeezed and off centre beside a camera cutout. Fixed in 0c0060e and looked at again: right.
- From reading the code: all five are fixed in 8c068cd (polling a lost device, late graphics errors, a lost surface, releasing a null window, and `CARGO_TARGET_DIR` in `build.py`).

## The emulator stops with an error now and then

Four times the emulator itself ended with `FATAL | Failed to unbox VkDeviceMemory 0x…`, each time while one copy of a scene was closing or opening beside another. Once it was the small test scene, so it is not about how heavy a scene is.

It looks like a fault in the emulator's graphics driver, set off by `MemoryHints::MemoryUsage`, which makes wgpu take many small blocks of graphics memory:

- All four were with that setting. With `MemoryHints::Performance` (first tried in a scratch copy) the same steps and all the checks above got through without one.
- The app showed no error, no crash and no lost device before it.
- The same open, draw and close, two copies side by side, gives no complaint from the Vulkan validation layers on a computer.

Since 0c0060e the app asks for large blocks on a software renderer. With that version, as it is, the same steps went through without a stop. Phones keep the small blocks, which take less memory: worth watching for on a real phone when a wallpaper is set.
