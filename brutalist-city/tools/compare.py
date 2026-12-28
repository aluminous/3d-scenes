"""Compares pictures from before a change with those from after it. Needs numpy and Pillow.

    python3 tools/compare.py OLD NEW SHEET.png [NAME ...]    how much the finished pictures differ, and all side by side
    python3 tools/compare.py OLD NEW steps NAME              the same for every picture on the way to a finished one

OLD and NEW are folders that `native shots` has written, with `all` for the second use, or tools/shots.mjs.
"""

import sys
from pathlib import Path

import numpy as np
from PIL import Image


def numbers(path):
    """Width, height, then four floats for each texel, the lowest row first."""
    raw = path.read_bytes()
    width, height = np.frombuffer(raw[:8], np.uint32)
    return np.frombuffer(raw[8:], np.float32).reshape(height, width, 4).astype(np.float64)


def steps(old, new, name):
    names = sorted(p.name for p in old.iterdir() if p.name.startswith(name + " ") and (new / p.name).exists())
    for n in names:
        a, b = numbers(old / n), numbers(new / n)
        # channels that a picture does not have are filled up differently
        used = [c for c in range(4) if np.ptp(a[..., c]) or np.ptp(b[..., c])] or [0]
        off = np.abs(a - b)[..., used]
        size = np.abs(a[..., used]).mean(axis=(0, 1))
        share = (off.max(axis=2) > 0.02 * np.maximum(1, np.abs(a[..., used]).max(axis=2))).mean() * 100
        print(f"{n[len(name) + 1:]:18} average {size.round(4)}  difference {off.mean(axis=(0, 1)).round(5)}  "
              f"largest {off.max(axis=(0, 1)).round(3)}  texels off by 2%: {share:.2f}%")


def pictures(old, new, sheet, wanted):
    rows = []
    for path in sorted(old.glob("*.png")):
        if not (new / path.name).exists() or wanted and path.stem not in wanted:
            continue
        a, b = (Image.open(folder / path.name).convert("RGB") for folder in (old, new))
        x, y = (np.asarray(p, np.float64) for p in (a, b))
        off = np.abs(x - y)
        # what is left once the noise of single pixels is averaged away
        h, w = (v // 8 * 8 for v in x.shape[:2])
        blocks = (y - x)[:h, :w].reshape(h // 8, 8, w // 8, 8, 3).mean(axis=(1, 3))
        print(f"{path.stem:10} average difference {off.mean():.2f} of 255, blocks of 8 by 8: {np.abs(blocks).mean():.2f}, "
              f"largest {np.abs(blocks).max():.0f}, brightness {x.mean():.1f} and {y.mean():.1f}")
        rows.append((a, b, Image.fromarray(np.clip(off * 6, 0, 255).astype(np.uint8))))
    if not rows:
        return
    width, height = max(r[0].width for r in rows) // 2, sum(r[0].height // 2 for r in rows)
    out = Image.new("RGB", (width * 3, height))
    y = 0
    for row in rows:
        for i, p in enumerate(row):
            out.paste(p.resize((p.width // 2, p.height // 2), Image.LANCZOS), (i * width, y))
        y += row[0].height // 2
    out.save(sheet)


if __name__ == "__main__":
    old, new, sheet, *names = sys.argv[1:]
    if sheet == "steps":
        steps(Path(old), Path(new), names[0])
    else:
        pictures(Path(old), Path(new), sheet, names)
