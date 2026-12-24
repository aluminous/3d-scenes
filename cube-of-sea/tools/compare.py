"""python3 tools/compare.py <folder of the original> <folder of the port> [names that begin with ...]

Compares the files that numbers.mjs and numbers.rs wrote. For scenes, which small roundings make drift apart in the
end, it also tells when they first differ by more than 0.01."""
import glob, os, sys
import numpy as np

ours, theirs = sys.argv[1:3]
for path in sorted(glob.glob(ours + '/*.f32')):
    name = os.path.basename(path)
    if sys.argv[3:] and not any(name.startswith(p) for p in sys.argv[3:]):
        continue
    width = int(name.split('.')[-2])
    a = np.fromfile(path, np.float32).reshape(-1, width).astype(float)
    other = os.path.join(theirs, name)
    if not os.path.exists(other):
        print(f'{name:36} missing')
        continue
    b = np.fromfile(other, np.float32).reshape(-1, width).astype(float)
    if name.split('.')[0].endswith('-index'): # triangles: neither their order counts nor which corner comes first
        a, b = (np.unique(np.take_along_axis(m, (m.argmin(axis=1)[:, None] + range(3)) % 3, axis=1), axis=0) for m in (a, b))
    n = min(len(a), len(b))
    size = '' if len(a) == len(b) else f'  SIZES {len(a)} {len(b)}'
    d = np.abs(a[:n] - b[:n])
    line = f'{name:36} rows {len(a):7}  span {np.ptp(a, axis=0).max():9.3f}  most {d.max():.2e}  mean {d.mean():.2e}{size}'
    if d.max() > 1e-3:
        row, col = np.unravel_index(d.argmax(), d.shape)
        line += f'  at row {row} column {col}: {a[row, col]:.4f} {b[row, col]:.4f}'
        off = np.nonzero((d > 0.01).any(axis=1))[0]
        line += f'  first off by 0.01: {off[0]}, rows off {len(off)}' if len(off) else ''
    print(line)
