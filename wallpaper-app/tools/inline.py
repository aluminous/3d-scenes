#!/usr/bin/env python3
"""Puts the pictures that a scene.json names into it, as the page with the controls in the app loads no files.
usage: inline.py SCENE.json > OUT.json    The pictures lie beside the scene.json."""
import base64, json, sys
from pathlib import Path

KINDS = {".webp": "image/webp", ".svg": "image/svg+xml", ".jpg": "image/jpeg", ".png": "image/png"}

def inline(file):
    file = Path(file)
    scene = json.loads(file.read_text(encoding="utf-8"))
    for control in scene["settings"] + scene.get("live", []):
        if name := control.get("pictures"):
            picture = file.parent / name
            if not picture.is_file() or picture.suffix not in KINDS: sys.exit(f"{file}: no picture {name} beside it, or not one of {', '.join(KINDS)}")
            control["pictures"] = f"data:{KINDS[picture.suffix]};base64,{base64.b64encode(picture.read_bytes()).decode()}"
    return scene

if __name__ == "__main__":
    if len(sys.argv) != 2: sys.exit(__doc__)
    print(json.dumps(inline(sys.argv[1]), ensure_ascii=False))
