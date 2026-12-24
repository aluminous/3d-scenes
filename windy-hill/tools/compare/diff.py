"""How far pictures differ.  python3 diff.py A.png B.png [OUT.png]
Prints the mean difference (0 to 255), the share of pixels that differ by more than 8 and by more than 32 in any colour, and the
difference that is left when both are blurred a little (shapes that moved by less than a pixel then hardly count).
OUT.png shows A, B and their difference four times as strong."""
import sys
import numpy as np
from PIL import Image, ImageFilter

def load(p, blur=0):
    i = Image.open(p).convert('RGB')
    return np.asarray(i.filter(ImageFilter.BoxBlur(blur)) if blur else i, np.float32)

a, b = load(sys.argv[1]), load(sys.argv[2])
d = np.abs(a - b)
m = d.max(axis=2)
soft = np.abs(load(sys.argv[1], 3) - load(sys.argv[2], 3))
print(f"mean {d.mean():.2f}  over 8: {(m > 8).mean()*100:.1f} %  over 32: {(m > 32).mean()*100:.1f} %  blurred: mean {soft.mean():.2f}, most {soft.max():.0f}")
if len(sys.argv) > 3:
    Image.fromarray(np.concatenate([a, b, np.clip(d*4, 0, 255)], 0 if a.shape[1] > a.shape[0] else 1).astype(np.uint8)).save(sys.argv[3])
