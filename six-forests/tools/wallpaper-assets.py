#!/usr/bin/env python3
"""Shrinks the pictures and models in assets/ to what the wallpaper carries inside its library.
usage: wallpaper-assets.py   (needs Pillow and numpy; writes rust/crates/wallpaper/assets)

A cell becomes 512 texels wide, as phones use them. WebP keeps colour at half the resolution, which suits colour, but
not slopes and heights. Those are stored as grey pictures instead, one channel below the other."""
import zlib
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent.parent
FROM, TO = HERE / "assets", HERE / "rust/crates/wallpaper/assets"
CELL = 512
COLUMNS = {"leaf": 4, "bark": 4, "ground": 3}
# kind: channels in use (none: it is a colour picture) and quality
KINDS = {"c": (0, 65), "n": (3, 35), "m": (2, 35)}

TO.mkdir(parents=True, exist_ok=True)
total = 0
for atlas, columns in COLUMNS.items():
    for kind, (channels, quality) in KINDS.items():
        picture = Image.open(FROM / f"{atlas}_{kind}.jpg").convert("RGB")
        width = columns * CELL
        picture = picture.resize((width, picture.height * width // picture.width), Image.BOX)
        if channels:
            texels = np.asarray(picture)
            stacked = np.concatenate([texels[..., i] for i in range(channels)])
            picture = Image.fromarray(np.repeat(stacked[..., None], 3, axis=2))
        out = TO / f"{atlas}_{kind}.webp"
        picture.save(out, quality=quality, method=6)
        total += out.stat().st_size
        print(f"{out.stat().st_size / 1e6:6.2f} MB  {out.name}")
models = TO / "models.json.z"
models.write_bytes(zlib.compress((FROM / "models.json").read_bytes(), 9))
total += models.stat().st_size
print(f"{models.stat().st_size / 1e6:6.2f} MB  {models.name}\n{total / 1e6:6.2f} MB  in all")
