"""python3 tools/compare-pictures.py <folder of the original> <folder of the port> [folder for pictures of the differences]

Compares the pictures that pictures.mjs and pictures.rs drew. Differences are in steps of 256, as the brightest channel of
a pixel shows them. In the pictures of the differences they are eight times as strong."""
import glob, os, sys
import numpy as np
from PIL import Image

ours, theirs = sys.argv[1:3]
for path in sorted(glob.glob(ours + '/*.png')):
    name = os.path.basename(path)
    other = os.path.join(theirs, name)
    if not os.path.exists(other):
        continue
    a, b = (np.asarray(Image.open(p).convert('RGB')).astype(int) for p in (path, other))
    if a.shape != b.shape:
        print(f'{name:18} SIZES {a.shape} {b.shape}')
        continue
    d = np.abs(a - b)
    most = d.max(axis=2)
    print(f'{name:18} mean {d.mean():6.3f}  over 3: {(most > 3).mean():7.3%}  over 10: {(most > 10).mean():7.3%}  over 40: {(most > 40).mean():7.3%}  most {most.max():3}'
          f'  shift {(b - a).mean(axis=(0, 1)).round(2)}')
    if sys.argv[3:]:
        os.makedirs(sys.argv[3], exist_ok=True)
        Image.fromarray((d * 8).clip(0, 255).astype(np.uint8)).save(os.path.join(sys.argv[3], name))
