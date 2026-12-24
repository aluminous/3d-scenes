# The shared wallpaper app in the emulator

Results for `wallpaper-app/`, whose files stay untouched here. Emulator: Android 14, x86_64, no hardware speed-up, drawn by a software renderer. So it shows whether things work, not how fast they are.

Version tried: 8a5fd80 (six scenes), and before it 1dda70c, 9aff797, 3746424 and c659e38. All seven checks were done on 1dda70c; on 8a5fd80 the settings in landscape, the cube of sea, the overgrown yard and setting the cube as wallpaper.

| | Check | Result |
|---|---|---|
| 1 | Picker, a card per scene, opens the scene | works |
| 2 | Settings change the picture, a tap hides them | works: squalls, islands, time of day, hour, detail |
| 3 | Set as wallpaper, home and lock screen, tick | works on both; the tick is on the right card |
| 4 | Gear in Android's preview opens the scene page | works, opened the page of the right scene |
| 5 | No processor time behind another app | works: 0.01 s in 20 s, for six drawing threads |
| 6 | Tilting the phone tips the water | works in the test scene on the home screen, to the lower side both ways, and level again after |
| 7 | Rotation, and leaving while it loads | works: left twice within seconds while the archipelago loaded, came back, turned to landscape and back |

Installing a new version over the old one also keeps the wallpaper: it came back by itself.

All six scenes draw on their pages, the heavier ones after a minute or more of loading on this slow renderer. The test scene, the archipelago and the cube of sea were also set as wallpaper. Between the loading color and the first picture a page can be black for a while. That comes from the emulator: its log says it gives up waiting for the first, very slow picture and shows it unfinished.

## Findings

- Settings panel in landscape: it was squeezed and off centre beside a camera cutout. Fixed in 0c0060e and looked at again: right.
- From reading the code: all five are fixed in 8c068cd (polling a lost device, late graphics errors, a lost surface, releasing a null window, and `CARGO_TARGET_DIR` in `build.py`).

## The emulator stops with an error now and then

Four times the emulator itself ended with `FATAL | Failed to unbox VkDeviceMemory 0x…`, each time while one copy of a scene was closing or opening beside another. Once it was the small test scene, so it is not about how heavy a scene is.

It looks like a fault in the emulator's graphics driver, set off by `MemoryHints::MemoryUsage`, which makes wgpu take many small blocks of graphics memory:

- All four were with that setting. With `MemoryHints::Performance` (first tried in a scratch copy) the same steps and all the checks above got through without one.
- The app showed no error, no crash and no lost device before it.
- The same open, draw and close, two copies side by side, gives no complaint from the Vulkan validation layers on a computer.

Since 0c0060e the app asks for large blocks on a software renderer. With that version, as it is, the same steps went through without a stop. Phones keep the small blocks, which take less memory: worth watching for on a real phone when a wallpaper is set.
