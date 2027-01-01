"""Packs the scans in work/ into the pictures the page loads.

    python3 pack.py            everything
    python3 pack.py ground     only the surfaces:  ../assets/ground/NAME_{c,n,m}.jpg; with names behind it, only those
    python3 pack.py plants     only the plants:    ../assets/plants{0,1}_{c,n,m}.jpg and ../core/src/atlas.rs
    python3 pack.py app        half as large as those in ../assets, for the wallpaper app: ../app/assets/

_c is colour. _n is normal x, normal y and roughness. _m is height and occlusion; for plants, the cut-out and how much
light shines through. Sheet 0 of the plants has single blades, leaves, seed heads and flowers, sheet 1 whole twigs.
"""

import math
import random
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

HERE = Path(__file__).resolve().parent
WORK, OUT = HERE / "work", HERE.parent / "assets"
S = 1024
R = random.Random(7)

# Surfaces in the order in which the shaders number them: name, scan, how much of the large blotches is taken out,
# so that the repetition does not show from afar.
GROUND = [
    ("gravel", "stadium_limestone_gravel_floor", 0.75),
    ("stones", "Ground062S", 0.8),
    ("moss", "Ground037", 0.7),
    ("soil", "Ground003", 0.8),
    ("thatch", "withered_grass", 0.8),
    ("schist", "Rock022", 0.35),
    ("lichen", "Rock045", 0.5),
    ("bark", "Bark012", 0.6),
    ("wood", "rough_wood", 0.3),
    ("wall", "castle_wall_varriation", 0.5),
    ("tiles", "clay_roof_tiles_02", 0.3),
    ("clods", "farm_soil", 0.8),
    ("face", "rock_face_01", 0.0),
    ("crag", "rock_face_02", 0.0),
    ("boulder", "rock_moss_set_01", 0.0),
    ("sward", "Grass004", 0.9),
]


def picture(path, mode):
    x = Image.open(path)
    if x.mode in ("I;16", "I"):
        x = Image.fromarray((np.asarray(x, float) / 257).astype("uint8"))
    return x.convert(mode)


def scan(name, kind, mode="RGB"):
    path = WORK / name / f"{kind}.jpg"
    if path.exists():
        return picture(path, mode)
    # a model's own sheet, which keeps occlusion and roughness in one picture
    of = lambda k: WORK / name / "textures" / f"{name}_{k}_1k.jpg"
    if kind in ("AmbientOcclusion", "Roughness") and of("arm").exists():
        return picture(of("arm"), "RGB").split()[("AmbientOcclusion", "Roughness").index(kind)]
    sheet = of({"Color": "diff", "NormalGL": "nor_gl", "Roughness": "rough"}.get(kind, "none"))
    return picture(sheet, mode) if sheet.exists() else None


def lin(c):
    return (np.asarray(c, float) / 255.0) ** 2.2


def srgb(c):
    return np.clip(c, 0, 1) ** (1 / 2.2) * 255


def image(x):
    return Image.fromarray(np.clip(np.rint(x), 0, 255).astype("uint8"))


def stretch(h):
    lo, hi = np.percentile(h, [1, 99])
    return np.clip((h - lo) / (hi - lo + 1e-6), 0, 1) * 255


def soften(x, sigma):
    """Gaussian blur that wraps around the edges."""
    f = np.fft.fftfreq(x.shape[0])[:, None] ** 2 + np.fft.fftfreq(x.shape[1])[None] ** 2
    k = np.exp(-2 * math.pi**2 * sigma**2 * f)
    if x.ndim == 3:
        k = k[..., None]
    return np.real(np.fft.ifft2(np.fft.fft2(x, axes=(0, 1)) * k, axes=(0, 1)))


def ground():
    folder = OUT / "ground"
    folder.mkdir(parents=True, exist_ok=True)
    total = 0
    for name, source, flat in [g for g in GROUND if not sys.argv[2:] or g[0] in sys.argv[2:]]:
        fit = lambda x: np.asarray(x if x.size == (S, S) else x.resize((S, S), Image.LANCZOS), float)
        c = lin(fit(scan(source, "Color")))
        c *= (c.mean((0, 1)) / np.maximum(soften(c, 90), 1e-4)) ** flat
        n = fit(scan(source, "NormalGL"))
        rough = fit(scan(source, "Roughness", "L"))
        height = scan(source, "Displacement", "L")
        height = stretch(fit(height)) if height else c @ [90, 130, 35]
        ao = scan(source, "AmbientOcclusion", "L")
        ao = fit(ao) if ao else np.clip(255 - 1.6 * np.maximum(soften(height, 12) - height, 0), 0, 255)
        sheets = {"c": srgb(c), "n": np.dstack([n[..., 0], n[..., 1], rough]), "m": np.dstack([height, ao, height])}
        for kind, quality in (("c", 80), ("n", 82), ("m", 76)):
            path = folder / f"{name}_{kind}.jpg"
            image(sheets[kind]).save(path, quality=quality, subsampling=2 if kind == "c" else 0, optimize=True)
            total += path.stat().st_size
    print(f"ground: {total / 1e6:.1f} MB")


class Sprite:
    """A cut-out: colour (light, 0 to 1), normal (-1 to 1), cut-out, roughness and how much light shines through."""

    def __init__(self, c, n, a, rough=0.55, thin=0.8):
        shape = a.shape
        self.c, self.n, self.a = c, n, a
        self.rough, self.thin = np.broadcast_to(rough, shape), np.broadcast_to(thin, shape)

    def scaled(self, k):
        h, w = self.a.shape
        size = (max(round(w * k), 1), max(round(h * k), 1))
        one = lambda x: np.asarray(Image.fromarray(np.asarray(x, "float32")).resize(size, Image.LANCZOS if k < 1 else Image.BICUBIC), float)
        # colours count by how solid they are, or the background would bleed into the edges
        a = np.clip(one(self.a), 0, 1)
        w = np.maximum(one(self.a + 1e-3), 1e-3)
        three = lambda x: np.dstack([one(x[..., i] * (self.a + 1e-3)) / w for i in range(3)])
        return Sprite(np.clip(three(self.c), 0, 1), three(self.n), a, np.clip(one(self.rough), 0, 1), np.clip(one(self.thin), 0, 1))

    def recolour(self, colour, keep=0.25, contrast=1.0):
        """Keeps the drawing of the leaf and gives it another colour."""
        l = self.c @ [0.3, 0.6, 0.1]
        mean = (l * self.a).sum() / self.a.sum()
        tint = np.asarray(colour)[None, None] * np.clip(l / mean, 0.2, 2.5)[..., None] ** contrast
        own = self.c * (np.dot(colour, [0.3, 0.6, 0.1]) / mean)
        return Sprite(np.clip(tint * (1 - keep) + own * keep, 0, 1), self.n, self.a, self.rough, self.thin)


def cut(name, box, turn=0):
    maps = [scan(name, k, m).crop(box) for k, m in (("Color", "RGB"), ("NormalGL", "RGB"), ("Opacity", "L"), ("Roughness", "L"))]
    if turn:
        maps = [x.transpose({90: Image.ROTATE_90, 180: Image.ROTATE_180, 270: Image.ROTATE_270}[turn]) for x in maps]
    n = np.asarray(maps[1], float) / 127.5 - 1
    for _ in range(turn // 90):  # the picture turned left, and so do the directions in it
        n = np.dstack([-n[..., 1], n[..., 0], n[..., 2]])
    return Sprite(lin(maps[0]), n, np.asarray(maps[2], float) / 255, np.asarray(maps[3], float) / 255)


def straight(s, wide, long):
    """A blade of grass pulled straight, so that it fills its strip and needs no cut-out."""
    h, w = s.a.shape
    solid = s.a > 0.5
    rows = np.nonzero(solid.sum(1) >= 3)[0]
    ys = np.linspace(rows[0] + 6, rows[-1] - 4, long)
    left = np.array([np.argmax(solid[y]) if solid[y].any() else np.nan for y in range(h)], float)
    right = np.array([w - 1 - np.argmax(solid[y][::-1]) if solid[y].any() else np.nan for y in range(h)], float)
    ok = ~np.isnan(left)
    smooth = lambda v: np.convolve(np.pad(np.interp(np.arange(h), np.nonzero(ok)[0], v[ok]), 6, "edge"), np.ones(13) / 13, "valid")
    l, r = np.interp(ys, np.arange(h), smooth(left)), np.interp(ys, np.arange(h), smooth(right))
    u = (np.arange(wide) + 0.5) / wide * 0.80 + 0.10
    x = l[:, None] + (r - l)[:, None] * u[None]
    y = np.repeat(ys[:, None], wide, 1)

    def at(m):
        x0, y0 = np.clip(np.floor(x).astype(int), 0, w - 2), np.clip(np.floor(y).astype(int), 0, h - 2)
        fx, fy = x - x0, y - y0
        if m.ndim == 3:
            fx, fy = fx[..., None], fy[..., None]
        return (m[y0, x0] * (1 - fx) + m[y0, x0 + 1] * fx) * (1 - fy) + (m[y0 + 1, x0] * (1 - fx) + m[y0 + 1, x0 + 1] * fx) * fy

    return Sprite(at(s.c), at(s.n), np.ones((long, wide)), at(s.rough))


class Sheet:
    """Rows of cut-outs, from the top left."""

    def __init__(self, size, gap=8):
        self.size, self.gap = size, gap
        self.c, self.n = np.zeros((size, size, 3)), np.zeros((size, size, 3))
        self.a, self.rough, self.thin = (np.zeros((size, size)) for _ in range(3))
        self.items, self.x, self.y, self.row = [], gap // 2, gap // 2, 0

    def add(self, group, s, gap=None):
        gap = self.gap if gap is None else gap
        h, w = s.a.shape
        if self.x + w + gap // 2 > self.size:
            self.x, self.y, self.row = self.gap // 2, self.y + self.row + self.gap, 0
        x, y = self.x, self.y
        if y + h > self.size:
            raise ValueError(f"the sheet is full at {group}")
        at = np.s_[y : y + h, x : x + w]
        self.c[at], self.n[at], self.a[at], self.rough[at], self.thin[at] = s.c, s.n, s.a, s.rough, s.thin
        low = s.a[-max(h // 40, 2) :]
        foot = float((low * (np.arange(w) + 0.5)).sum() / low.sum() / w) if low.sum() > 0.5 else 0.5
        self.items.append((group, (x, y, w, h), foot))
        self.x, self.row = x + w + gap, max(self.row, h)

    def save(self, k):
        # spread the colours outwards, so that nothing else shows at the edges
        c, n, a = self.c * self.a[..., None], self.n * self.a[..., None], self.a.copy()
        levels = [(c, n, a)]
        while levels[-1][2].shape[0] > 4:
            half = lambda x: (x[::2, ::2] + x[1::2, ::2] + x[::2, 1::2] + x[1::2, 1::2]) / 4
            levels.append(tuple(half(x) for x in levels[-1]))
        c, n, a = levels.pop()
        fill = lambda x, w: x / np.maximum(w, 1e-6)[..., None]
        back = (fill(c, a), fill(n, a))
        while levels:
            c, n, a = levels.pop()
            up = [np.repeat(np.repeat(x, 2, 0), 2, 1) for x in back]
            w = np.clip(a * 4, 0, 1)[..., None]
            back = (fill(c, a) * w + up[0] * (1 - w), fill(n, a) * w + up[1] * (1 - w))
        c, n = back
        n = n / np.maximum(np.linalg.norm(n, axis=2, keepdims=True), 1e-3)
        total = 0
        sheets = {
            "c": srgb(c),
            "n": np.dstack([n[..., 0] * 127.5 + 127.5, n[..., 1] * 127.5 + 127.5, self.rough * 255]),
            "m": np.dstack([self.a * 255, self.thin * 255, self.a * 255]),
        }
        for kind, quality in (("c", 84), ("n", 80), ("m", 80)):
            path = OUT / f"plants{k}_{kind}.jpg"
            image(sheets[kind]).save(path, quality=quality, subsampling=0, optimize=True)
            total += path.stat().st_size
        print(f"plants{k}: {total / 1e6:.1f} MB, {self.y + self.row} of {self.size} rows used")


class Canvas:
    """Lays cut-outs over each other, those at the back first."""

    def __init__(self, w, h):
        self.w, self.h = w, h
        self.c, self.n = np.zeros((h, w, 3)), np.zeros((h, w, 3))
        self.a, self.rough, self.thin, self.lit = (np.zeros((h, w)) for _ in range(4))

    def lay(self, x, y, c, n, a, rough, thin):
        """Puts arrays with their top left corner at x, y."""
        h, w = a.shape
        x0, y0, x1, y1 = max(x, 0), max(y, 0), min(x + w, self.w), min(y + h, self.h)
        if x1 <= x0 or y1 <= y0:
            return
        to, of = np.s_[y0:y1, x0:x1], np.s_[y0 - y : y1 - y, x0 - x : x1 - x]
        k = a[of]
        old = self.a[to] * (1 - k)
        new = np.maximum(k + old, 1e-6)
        mix = lambda m, v: ((v[of] if isinstance(v, np.ndarray) else v) * (k if m.ndim == 2 else k[..., None])
                            + m[to] * (old if m.ndim == 2 else old[..., None])) / (new if m.ndim == 2 else new[..., None])
        self.c[to], self.n[to], self.rough[to], self.thin[to] = mix(self.c, c), mix(self.n, n), mix(self.rough, rough), mix(self.thin, thin)
        self.lit[to] = mix(self.lit, 1.0)
        self.a[to] = k + old

    def dim(self, x, y, a, wide, drop, much):
        """What lies behind a leaf gets less light, most of all right below it."""
        pad = int(3 * wide) + 1
        soft = soften(np.pad(a, pad), wide)
        h, w = soft.shape
        x, y = x - pad, y - pad + int(drop)
        x0, y0, x1, y1 = max(x, 0), max(y, 0), min(x + w, self.w), min(y + h, self.h)
        if x1 > x0 and y1 > y0:
            self.lit[y0:y1, x0:x1] *= 1 - much * np.clip(soft[y0 - y : y1 - y, x0 - x : x1 - x], 0, 1)

    def leaf(self, s, x, y, angle, long, squash=1.0, tilt=(0.0, 0.0), shade=1.0, dim=0.0):
        """A leaf whose stalk ends at x, y and which points to `angle` (0 up, clockwise)."""
        h, w = s.a.shape
        k = long / h
        ca, sa = math.cos(angle), math.sin(angle)
        corners = [(u * w * k * squash, -v * long) for u, v in ((-0.5, 0), (0.5, 0), (-0.5, 1), (0.5, 1))]
        turned = [(px * ca - py * sa, px * sa + py * ca) for px, py in corners]
        x0, y0 = math.floor(x + min(p[0] for p in turned)) - 1, math.floor(y + min(p[1] for p in turned)) - 1
        x1, y1 = math.ceil(x + max(p[0] for p in turned)) + 1, math.ceil(y + max(p[1] for p in turned)) + 1
        # from the picture back to the leaf
        fx, fy = w / 2 + 0.0, h
        a = ca / (k * squash)
        b = sa / (k * squash)
        d, e = -sa / k, ca / k
        ox, oy = x0 - x, y0 - y
        affine = (a, b, fx + a * ox + b * oy, d, e, fy + d * ox + e * oy)
        size = (x1 - x0, y1 - y0)
        near = s if k > 0.5 else s.scaled(k * 1.5)
        if near is not s:
            q = near.a.shape[0] / h
            affine = tuple(v * q for v in affine)
        take = lambda m: np.asarray(Image.fromarray(np.asarray(m, "float32")).transform(size, Image.AFFINE, affine, Image.BICUBIC), float)
        alpha = np.clip(take(near.a), 0, 1)
        three = lambda m: np.dstack([take(m[..., i]) for i in range(3)])
        n = three(near.n)
        nx, ny = n[..., 0] * ca + n[..., 1] * sa + tilt[0], -n[..., 0] * sa + n[..., 1] * ca + tilt[1]
        if dim:
            self.dim(x0, y0, alpha, long * 0.06, long * 0.13, dim)
        self.lay(x0, y0, np.clip(three(near.c), 0, 1) * shade, np.dstack([nx, ny, np.maximum(n[..., 2], 0.3)]), alpha, take(near.rough), take(near.thin))

    def twig(self, points, width, colour=(0.07, 0.05, 0.03)):
        """A bent stalk through the points, thinner towards the end."""
        q = 4
        mask = Image.new("L", (self.w * q, self.h * q))
        d = ImageDraw.Draw(mask)
        for i in range(len(points) - 1):
            t = 1 - i / len(points)
            r = width * (0.35 + 0.65 * t) * q / 2
            (x0, y0), (x1, y1) = points[i], points[i + 1]
            d.line((x0 * q, y0 * q, x1 * q, y1 * q), 255, max(round(2 * r), 1))
            d.ellipse((x1 * q - r, y1 * q - r, x1 * q + r, y1 * q + r), 255)
        a = np.asarray(mask.resize((self.w, self.h), Image.BOX), float) / 255
        soft = np.asarray(mask.resize((self.w, self.h), Image.BOX).filter(ImageFilter.GaussianBlur(max(width * 0.4, 0.7))), float) / 255
        gy, gx = np.gradient(soft)
        n = np.dstack([-gx * 4, gy * 4, np.ones_like(a)])
        n /= np.linalg.norm(n, axis=2, keepdims=True)
        c = np.broadcast_to(np.asarray(colour), a.shape + (3,)) * (0.8 + 0.4 * np.random.default_rng(3).random(a.shape))[..., None]
        self.lay(0, 0, c, n, a, np.full_like(a, 0.8), np.zeros_like(a))

    def sprite(self):
        # on the whole it is as bright as without the shade
        lit = self.lit / ((self.lit * self.a).sum() / self.a.sum())
        return Sprite(self.c * lit[..., None], self.n, self.a, self.rough, self.thin)


# ---- flowers that are drawn


def grid(size):
    v = (np.arange(size) + 0.5) / size * 2 - 1
    return np.meshgrid(v, -v)


def dome(x, y, k=0.6):
    n = np.dstack([x * k, y * k, np.sqrt(np.clip(1 - (x * x + y * y) * k * k, 0.05, 1))])
    return n / np.linalg.norm(n, axis=2, keepdims=True)


def edge(d, soft):
    """1 inside, 0 outside, where d is the distance to the edge, negative inside."""
    return np.clip(0.5 - d / soft, 0, 1)


def grain(size, waves, seed):
    x = np.random.default_rng(seed).normal(size=(size, size))
    x = soften(x, size / waves)
    return x / x.std()


def umbel(seed, size=320):
    """A small head of wild carrot or hogweed from above: many white flowers on rays of green."""
    g = random.Random(seed)
    x, y = grid(size)
    c, a, n = np.zeros((size, size, 3)), np.zeros((size, size)), dome(x, y, 0.7)
    spots = []
    for _ in range(4000):
        r, t = math.sqrt(g.random()) * 0.86, g.random() * math.tau
        p = (r * math.cos(t), r * math.sin(t))
        if all((p[0] - q[0]) ** 2 + (p[1] - q[1]) ** 2 > 0.155**2 for q in spots):
            spots.append(p)
    for p in spots:  # the rays
        d = np.abs(x * p[1] - y * p[0]) / max(math.hypot(*p), 1e-3)
        k = edge(d - 0.012, 0.02) * (x * p[0] + y * p[1] > 0) * (x * x + y * y < p[0] ** 2 + p[1] ** 2)
        c = c * (1 - k[..., None]) + np.array([0.16, 0.24, 0.05]) * k[..., None]
        a = np.maximum(a, k)
    g.shuffle(spots)
    for p in spots:
        r = 0.105 * g.uniform(0.85, 1.2) * (0.85 + 0.3 * math.hypot(*p))
        turn, shade = g.random() * math.tau, g.uniform(0.72, 1.0)
        for i in range(5):
            t = turn + i * math.tau / 5
            u, v = x - p[0] - math.cos(t) * r * 0.62, y - p[1] - math.sin(t) * r * 0.62
            along, across = u * math.cos(t) + v * math.sin(t), -u * math.sin(t) + v * math.cos(t)
            d = np.hypot(along / 1.05, across / 0.82) - r * 0.5
            k = edge(d, 0.02)[..., None]
            lit = shade * (0.82 + 0.18 * np.clip(-d / (r * 0.4), 0, 1))
            c = c * (1 - k) + np.dstack([lit * 0.86, lit * 0.88, lit * 0.80]) * k
            a = np.maximum(a, k[..., 0])
        k = edge(np.hypot(x - p[0], y - p[1]) - r * 0.17, 0.015)[..., None]
        c = c * (1 - k) + np.array([0.42, 0.46, 0.14]) * k
    return Sprite(c, n, a, 0.7, 0.55)


def poppy_petal(seed, size=384):
    """One of four petals, its foot at the bottom middle: fan-shaped, finely creased, black at the foot."""
    g = np.random.default_rng(seed)
    x, y = grid(size)
    v = (y + 1) / 2
    r, t = np.hypot(x, v * 1.02), np.arctan2(x, v * 1.02 + 1e-6)
    rim = 0.93 + 0.02 * np.sin(t * 5 + seed) + 0.018 * np.sin(t * 13 + seed * 2.1) + 0.008 * np.sin(t * 31 + seed)
    a = edge(np.maximum(r - rim, (np.abs(t) - 1.02 - 0.25 * r) * r), 0.012)
    fan = np.interp(t.ravel(), np.linspace(-1.6, 1.6, 360), np.convolve(g.normal(size=360), np.ones(3) / 3, "same")).reshape(t.shape)
    wide = np.interp(t.ravel(), np.linspace(-1.6, 1.6, 40), g.normal(size=40)).reshape(t.shape)
    crease = grain(size, 90, seed) * 0.35 + fan * 0.55 + wide * 0.35
    lit = np.clip(1 + 0.13 * crease * np.clip(r * 1.6, 0, 1), 0.5, 1.5)
    c = np.dstack([0.62 * lit, 0.022 * lit**2, 0.008 * lit**2])
    c += np.dstack([0.12 * v, 0.03 * v**2, 0.004 * v])
    spot = edge(np.hypot(x / 0.23, (v - 0.10) / 0.17) - 1 + 0.12 * fan, 0.25)[..., None]
    c = c * (1 - spot) + np.array([0.012, 0.004, 0.010]) * spot
    gy, gx = np.gradient(soften(crease, 1.2))
    n = np.dstack([-gx * 0.9, gy * 0.9, np.ones_like(a)])
    n /= np.linalg.norm(n, axis=2, keepdims=True)
    return Sprite(np.clip(c, 0, 1), n, a, 0.42, np.clip(0.95 - spot[..., 0] * 0.8, 0, 1))


def poppy_heart(size=160):
    x, y = grid(size)
    r, t = np.hypot(x, y), np.arctan2(y, x)
    hairs = 0.5 + 0.5 * np.sin(t * 46 + np.sin(t * 9) * 2)
    c = np.dstack([0.02 + 0.03 * hairs, 0.015 + 0.015 * hairs, 0.03 + 0.04 * hairs])
    a = np.maximum(edge(r - 0.42, 0.04), edge(r - 0.80 - 0.1 * np.sin(t * 17), 0.05) * (hairs > 0.35))
    g = np.random.default_rng(2)
    for _ in range(70):
        q, w = g.uniform(0.6, 0.88), g.uniform(0, math.tau)
        k = edge(np.hypot(x - q * math.cos(w), y - q * math.sin(w)) - 0.035, 0.02)
        c = c * (1 - k[..., None]) + np.array([0.05, 0.045, 0.06]) * g.uniform(0.6, 1.6) * k[..., None]
        a = np.maximum(a, k)
    k = edge(r - 0.34, 0.03)[..., None]
    rays = 0.75 + 0.25 * np.cos(t * 10)
    c = c * (1 - k) + np.dstack([0.16 * rays, 0.22 * rays, 0.09 * rays]) * k * (0.5 + 0.5 * r[..., None] / 0.34)
    return Sprite(c, dome(x, y, 0.8), a, 0.7, 0.1)


def cornflower(seed, size=256):
    g = random.Random(seed)
    x, y = grid(size)
    c, a = np.zeros((size, size, 3)), np.zeros((size, size))

    def put(k, colour):
        nonlocal c, a
        c = c * (1 - k[..., None]) + np.asarray(colour) * k[..., None]
        a = np.maximum(a, k)

    count = 9
    for i in range(count):
        t = i * math.tau / count + g.uniform(-0.15, 0.15)
        long, shade = g.uniform(0.82, 0.97), g.uniform(0.75, 1.2)
        for j in range(-2, 3):  # each flower at the rim ends in five tips
            s = t + j * 0.13
            along, across = x * math.cos(s) + y * math.sin(s), -x * math.sin(s) + y * math.cos(s)
            q = np.clip((along - 0.18) / (long - 0.1 * abs(j) - 0.18), 0, 1)
            half = 0.075 * np.sin(np.clip(q, 0, 1) * math.pi) ** 0.8 * (0.4 + q)
            put(edge(np.abs(across) - half, 0.02) * (q > 0) * (q < 1), np.array([0.05, 0.085, 0.62]) * shade * (1 - 0.05 * abs(j)))
    for _ in range(60):
        r, t = 0.30 * math.sqrt(g.random()), g.random() * math.tau
        put(edge(np.hypot(x - r * math.cos(t), y - r * math.sin(t)) - 0.035, 0.02), np.array([0.10, 0.03, 0.34]) * g.uniform(0.4, 1.7))
    return Sprite(c, dome(x, y, 0.5), a, 0.65, 0.7)


def buttercup(seed, size=192):
    g = random.Random(seed)
    x, y = grid(size)
    c, a = np.zeros((size, size, 3)), np.zeros((size, size))
    for i in range(5):
        t = i * math.tau / 5 + g.uniform(-0.1, 0.1)
        along, across = x * math.cos(t) + y * math.sin(t), -x * math.sin(t) + y * math.cos(t)
        d = np.hypot((along - 0.50) / 0.46, across / (0.40 + 0.06 * along)) - 1
        k = edge(d, 0.04)
        lit = (0.78 + 0.22 * np.clip(-d * 2, 0, 1)) * g.uniform(0.88, 1.05)
        c = c * (1 - k[..., None]) + np.dstack([0.90 * lit, 0.60 * lit, 0.012 * lit]) * k[..., None]
        a = np.maximum(a, k)
    for _ in range(46):
        r, t = 0.24 * math.sqrt(g.random()), g.random() * math.tau
        k = edge(np.hypot(x - r * math.cos(t), y - r * math.sin(t)) - 0.028, 0.02)[..., None]
        c = c * (1 - k) + np.array([0.66, 0.44, 0.02]) * g.uniform(0.6, 1.2) * k
    k = edge(np.hypot(x, y) - 0.10, 0.03)[..., None]
    c = c * (1 - k) + np.array([0.30, 0.36, 0.03]) * k
    return Sprite(c, dome(x, y, 0.45), a, 0.28, 0.6)


def pea_flower(seed, size=128):
    """A flower of broom from the side."""
    g = random.Random(seed)
    x, y = grid(size)
    c, a = np.zeros((size, size, 3)), np.zeros((size, size))
    for (px, py), (rx, ry), turn, shade in (((-0.05, 0.28), (0.62, 0.56), 0.2, 0.92), ((0.12, -0.12), (0.56, 0.36), -0.5, 1.0), ((0.02, -0.42), (0.46, 0.22), -0.3, 0.80)):
        turn += g.uniform(-0.2, 0.2)
        u, v = (x - px) * math.cos(turn) + (y - py) * math.sin(turn), -(x - px) * math.sin(turn) + (y - py) * math.cos(turn)
        d = np.hypot(u / rx, v / ry) - 1
        k = edge(d, 0.05)
        lit = shade * (0.80 + 0.25 * np.clip(-d, 0, 1))
        c = c * (1 - k[..., None]) + np.dstack([0.88 * lit, 0.58 * lit, 0.015 * lit]) * k[..., None]
        a = np.maximum(a, k)
    return Sprite(c, dome(x, y, 0.6), a, 0.5, 0.75)


# ---- twigs


def shoot(w, h, bend, start=0.5, top=0.30, steps=24):
    x, points = start * w, []
    for i in range(steps + 1):
        t = i / steps
        points.append((x + bend * w * t * t, h - 2 - t * h * (1 - top)))
    return points


def leafy(leaves, w=400, h=400, *, count, long, spread, bend=0.0, colours, squash=(0.45, 1.0), side_twigs=3, wood=5.0):
    """Leaves along a twig and its side twigs, the ones behind darker."""
    art = Canvas(w, h)
    main = shoot(w, h, bend * R.choice((-1, 1)))
    twigs = [main]
    for i in range(side_twigs):
        j = int(len(main) * (0.15 + 0.6 * (i + R.random() * 0.6) / side_twigs))
        x, y = main[j]
        s = (1 if i % 2 else -1) * R.uniform(0.5, 1.0)
        reach = h * R.uniform(0.30, 0.46) * (1.1 - 0.5 * j / len(main))
        twigs.append([(x + s * reach * t * (1 - 0.25 * t), y - reach * t * (0.45 + 0.45 * t)) for t in np.linspace(0, 1, 12)])
    marks = []
    for twig in twigs:
        share = max(round(count * len(twig) / sum(map(len, twigs))), 2)
        for i in range(share):
            t = (i + R.random() * 0.7) / share
            k = min(int((0.12 + 0.88 * t) * (len(twig) - 1)), len(twig) - 2)
            (x0, y0), (x1, y1) = twig[k], twig[k + 1]
            along = math.atan2(x1 - x0, y0 - y1)
            turn = (1 if i % 2 else -1) * spread * R.uniform(0.5, 1.2) * (1 - 0.75 * t**4)
            marks.append((R.random(), x0, y0, along + turn))
        (x0, y0), (x1, y1) = twig[-2], twig[-1]
        marks.append((0.95, x1, y1, math.atan2(x1 - x0, y0 - y1)))
    lay(art, marks, twigs, leaves, colours, long, squash, wood)
    return art.sprite()


def loose(leaves, w=400, h=400, *, count, long, tufts, colours, reach=0.33, bare=0.6, squash=(0.45, 1.0), wood=4.5):
    """Leaves in tufts at the ends of side twigs. Light falls between them, or the whole would look like one large leaf from afar."""
    art = Canvas(w, h)
    main = shoot(w, h, 0.09 * R.choice((-1, 1)), top=0.32)
    ends = []
    while len(ends) < tufts:
        some = [(R.uniform(0, 2 * math.pi), math.sqrt(R.random()) * reach) for _ in range(30)]
        some = [(w * (0.5 + math.cos(a) * r), h * (0.50 - math.sin(a) * r)) for a, r in some]
        ends.append(max(some, key=lambda p: min((math.dist(p, q) for q in ends), default=0)))
    twigs = [main]
    for x1, y1 in ends:
        # each leaves the main one some way below its own end
        below = [k for k, (x, y) in enumerate(main) if y > y1 + 0.35 * abs(x - x1)]
        x0, y0 = main[max(below, default=1)]
        dx, dy, bow = x1 - x0, y1 - y0, R.uniform(-0.12, 0.12)
        twigs.append([(x0 + dx * t + bow * dy * math.sin(math.pi * t), y0 + dy * t * (0.75 + 0.25 * t) - 0.5 * bow * dx * math.sin(math.pi * t))
                      for t in np.linspace(0, 1, 10)])
    marks = []
    for twig in twigs:
        n = max(round(count / len(twigs) * R.uniform(0.7, 1.3)), 2)
        (x0, y0), (x1, y1) = twig[-3], twig[-1]
        along = math.atan2(x1 - x0, y0 - y1)
        for i in range(n):
            # most of them stand round the end
            x, y = twig[int((1 - bare * (i / n) ** 1.6) * (len(twig) - 1))]
            turn = 0 if i == 0 else (1 if i % 2 else -1) * R.uniform(0.55, 1.75)
            marks.append((R.random(), x, y, along + turn + R.uniform(-0.25, 0.25)))
    lay(art, marks, twigs, leaves, colours, long, squash, wood)
    return art.sprite()


def lay(art, marks, twigs, leaves, colours, long, squash, wood):
    """Half of the leaves behind the wood and half before it, darker the farther they are behind."""
    marks.sort()
    for i, (_, x, y, angle) in enumerate(marks):
        if i == len(marks) // 2:
            for twig in twigs:
                art.twig(twig, wood if twig is twigs[0] else wood * 0.6)
        s, colour = R.choice(leaves), R.choice(colours)
        shade = (0.62 + 0.38 * i / len(marks)) * R.uniform(0.80, 1.20)
        tilt = (R.uniform(-0.55, 0.55), R.uniform(-0.45, 0.55))
        art.leaf(s.recolour(colour), x, y, angle, long * R.uniform(0.75, 1.15), R.uniform(*squash), tilt, shade, 0.80)


def sprays(sources, w, h, count, long, spread, colours):
    """Flat sprays of cypress on one stem."""
    art = Canvas(w, h)
    main = shoot(w, h, R.uniform(-0.05, 0.05), top=0.5)
    for i in range(count):
        t = (i + R.random() * 0.5) / count
        k = min(int(t * (len(main) - 1)), len(main) - 2)
        x, y = main[k]
        angle = (1 if i % 2 else -1) * spread * R.uniform(0.4, 1.1) * (1 - 0.8 * t * t)
        s = R.choice(sources)
        art.leaf(s.recolour(R.choice(colours), 0.35), x, y, angle, long * R.uniform(0.7, 1.1) * (1.1 - 0.4 * t), R.uniform(0.7, 1.0),
                 (R.uniform(-0.5, 0.5), R.uniform(-0.3, 0.5)), (0.55 + 0.45 * t) * R.uniform(0.85, 1.15), 0.65)
    return art.sprite()


def needles(w, h, tufts, long, colours):
    """The tip of a pine branch: tufts of long needles."""
    q = 3
    colour, normal, mask = Image.new("RGB", (w * q, h * q)), Image.new("RGB", (w * q, h * q), (128, 128, 255)), Image.new("L", (w * q, h * q))
    dc, dn, dm = ImageDraw.Draw(colour), ImageDraw.Draw(normal), ImageDraw.Draw(mask)
    main = shoot(w, h, R.uniform(-0.08, 0.08), top=0.42)
    for i in range(len(main) - 1):
        line = (*[v * q for v in main[i]], *[v * q for v in main[i + 1]])
        dc.line(line, (74, 58, 40), 5 * q)
        dm.line(line, 255, 5 * q)
    for i in range(tufts):
        t = 0.25 + 0.75 * (i + R.random() * 0.6) / tufts
        x, y = main[min(int(t * (len(main) - 1)), len(main) - 1)]
        for _ in range(46):
            angle = R.gauss(0, 0.72 if t > 0.9 else 1.0) + (0 if t > 0.9 else (1 if i % 2 else -1) * 0.5)
            l = long * R.uniform(0.6, 1.05)
            x1, y1 = x + math.sin(angle) * l, y - math.cos(angle) * l * R.uniform(0.75, 1.0)
            c = np.asarray(R.choice(colours)) * R.uniform(0.6, 1.3)
            bend = R.uniform(-0.12, 0.12) * l
            mid = ((x + x1) / 2 + math.cos(angle) * bend, (y + y1) / 2 + math.sin(angle) * bend)
            pts = [(x * q, y * q), (mid[0] * q, mid[1] * q), (x1 * q, y1 * q)]
            dc.line(pts, tuple(int(v) for v in srgb(c)), 5)
            side = R.uniform(-0.6, 0.6)
            dn.line(pts, (int(128 + 100 * math.cos(angle) * side), int(128 + 100 * math.sin(angle) * side), 200), 5)
            dm.line(pts, 255, 5)
    fit = lambda x: np.asarray(x.resize((w, h), Image.BOX), float)
    a = fit(mask) / 255
    c = lin(fit(colour)) / np.maximum(a, 0.05)[..., None] ** 1.0
    n = fit(normal) / 127.5 - 1
    return Sprite(np.clip(c, 0, 1), n, np.clip(a * 1.25, 0, 1), 0.5, 0.35)


def broom(w=400, h=400, flowers=190):
    """Rush-like green shoots of Spanish broom with yellow flowers along their ends."""
    art = Canvas(w, h)
    peas = [pea_flower(i) for i in range(4)]
    shoots = []
    for i in range(19):
        start = 0.5 + R.uniform(-0.06, 0.06)
        lean = R.uniform(-0.42, 0.42)
        top = R.uniform(0.02, 0.30)
        shoots.append([((start + lean * t ** 1.3) * w, h - 2 - t * h * (1 - top)) for t in np.linspace(0, 1, 14)])
    for i, p in enumerate(shoots):
        art.twig(p, 3.2, np.array([0.07, 0.13, 0.03]) * R.uniform(0.7, 1.4))
        for _ in range(flowers // len(shoots)):
            t = 1 - R.random() ** 1.5 * 0.55
            x, y = p[min(int(t * 13), 13)]
            art.leaf(R.choice(peas), x + R.uniform(-7, 7), y + 8, R.uniform(-1.3, 1.3), R.uniform(15, 24), R.uniform(0.7, 1), (0, 0.2), R.uniform(0.75, 1.1))
    return art.sprite()


def plants():
    sheet = Sheet(2048)
    # grass blades, their feet at the bottom
    blades = [("Foliage008", b, 90) for b in ((48, 60, 988, 144), (60, 160, 960, 312), (44, 496, 988, 592), (84, 636, 940, 728), (28, 756, 992, 824), (112, 916, 948, 980))]
    blades += [("Foliage006", b, 0) for b in ((72, 56, 124, 980), (208, 52, 256, 444), (220, 540, 268, 1016), (384, 536, 432, 996))]
    blades += [("Foliage001", b, 0) for b in ((28, 100, 104, 928), (144, 60, 196, 928), (340, 100, 392, 924), (416, 100, 508, 928), (544, 116, 596, 932), (740, 112, 808, 932))]
    for name, box, turn in blades:
        sheet.add("BLADES", straight(cut(name, box, turn), 32, 512), gap=0)
    sheet.x += 8
    for box in ((80, 140, 220, 700), (385, 100, 465, 835), (605, 125, 735, 780), (848, 82, 915, 890)):
        sheet.add("OAT", cut("Foliage002", box).scaled(0.70))
    for box in ((25, 130, 185, 420), (384, 180, 525, 470), (676, 175, 750, 450), (755, 175, 985, 570)):
        sheet.add("BROME", cut("Foliage003", box))
    for box in ((48, 70, 100, 404), (262, 60, 326, 424), (636, 112, 696, 392), (930, 200, 976, 470), (636, 490, 680, 792), (772, 570, 816, 876)):
        sheet.add("SPIKELETS", cut("Foliage004", box))
    leaf = {
        "OAK": [("LeafSet016", b, 0) for b in ((44, 32, 276, 472), (340, 44, 612, 440), (32, 568, 332, 972), (388, 580, 644, 960), (700, 576, 944, 972))],
        "ELM": [("LeafSet014", b, 0) for b in ((56, 56, 268, 516), (744, 48, 968, 472), (60, 552, 308, 984))],
        "BEECH": [("LeafSet024", b, 0) for b in ((44, 4, 300, 340), (396, 0, 628, 336), (48, 348, 292, 676))],
        "LANCE": [("LeafSet013", b, 0) for b in ((188, 84, 272, 412), (332, 48, 428, 444), (508, 56, 604, 444), (700, 56, 796, 432))],
        "WEED": [("LeafSet020", b, 0) for b in ((40, 48, 156, 456), (224, 64, 340, 456), (592, 36, 764, 480), (844, 32, 972, 476))],
        "LOBED": [("LeafSet026", b, 90) for b in ((352, 48, 676, 184), (688, 52, 1012, 200), (696, 312, 1016, 452))],
        "CRANESBILL": [("LeafSet025", b, 0) for b in ((12, 8, 316, 316), (708, 24, 1012, 312), (696, 344, 1016, 680))],
        "SPRAY": [("LeafSet019", b, 270) for b in ((72, 312, 928, 632), (32, 648, 960, 1004))],
    }
    size = {"OAK": 0.6, "ELM": 0.5, "BEECH": 0.6, "LANCE": 0.65, "WEED": 0.65, "LOBED": 0.75, "CRANESBILL": 0.72, "SPRAY": 0.62}
    whole = {k: [cut(*x) for x in v] for k, v in leaf.items()}
    for group in ("OAK", "ELM", "BEECH", "LANCE", "WEED", "LOBED", "CRANESBILL", "SPRAY"):
        for s in whole[group]:
            sheet.add(group, s.scaled(size[group]))
    for box in ((52, 160, 340, 444), (364, 156, 652, 468), (704, 164, 976, 440), (28, 516, 368, 860), (384, 560, 668, 840), (708, 572, 1000, 868)):
        s = cut("FlowerSet001", box)
        x, y = np.meshgrid(np.linspace(-1, 1, s.a.shape[1]), np.linspace(1, -1, s.a.shape[0]))
        s.thin = np.clip((np.hypot(x, y) - 0.35) * 6, 0, 0.6)  # the yellow middle is solid
        sheet.add("DAISY", s.scaled(0.62))
    for i in range(3):
        sheet.add("UMBEL", umbel(i + 1).scaled(0.5))
    for i in range(3):
        sheet.add("PETAL", poppy_petal(i + 1).scaled(0.5))
    sheet.add("HEART", poppy_heart())
    for i in range(2):
        sheet.add("CORNFLOWER", cornflower(i + 1).scaled(0.6))
    for i in range(2):
        sheet.add("BUTTERCUP", buttercup(i + 1).scaled(0.7))
    for i in range(3):
        sheet.add("PEA", pea_flower(i + 1))
    sheet.save(0)

    twigs = Sheet(2048)
    oak = [(0.085, 0.135, 0.026), (0.070, 0.118, 0.022), (0.105, 0.155, 0.030)]
    for i in range(5):
        twigs.add("OAK_TWIG", loose(whole["OAK"], count=30, long=88, tufts=8, colours=oak))
    elm = [(0.090, 0.150, 0.030), (0.075, 0.130, 0.026), (0.115, 0.170, 0.036)]
    for i in range(4):
        twigs.add("ELM_TWIG", loose(whole["ELM"], count=42, long=76, tufts=9, colours=elm, bare=0.9))
    olive = [(0.105, 0.135, 0.070), (0.085, 0.115, 0.055), (0.21, 0.235, 0.175), (0.13, 0.16, 0.09)]
    for i in range(4):
        twigs.add("OLIVE_TWIG", leafy(whole["LANCE"], count=54, long=92, spread=0.75, bend=0.16, colours=olive, side_twigs=5, wood=4.0))
    poplar = [(0.10, 0.165, 0.034), (0.082, 0.140, 0.028), (0.125, 0.185, 0.045)]
    for i in range(3):
        twigs.add("POPLAR_TWIG", loose(whole["BEECH"], count=38, long=70, tufts=8, colours=poplar, bare=0.9))
    cypress = [(0.030, 0.062, 0.020), (0.038, 0.075, 0.024), (0.026, 0.052, 0.018)]
    for i in range(3):
        twigs.add("CYPRESS_TWIG", sprays(whole["SPRAY"], 300, 400, 9, 215, 0.62, cypress))
    pine = [(0.055, 0.105, 0.030), (0.070, 0.125, 0.036), (0.045, 0.085, 0.026)]
    for i in range(3):
        twigs.add("PINE_TWIG", needles(400, 360, 9, 120, pine))
    for i in range(3):
        twigs.add("BROOM_TWIG", broom())
    twigs.save(1)

    with open(HERE.parent / "core/src/atlas.rs", "w") as f:
        f.write("//! Where things are on the plant sheets: x, y, width, height in texels, and where the stalk leaves at the bottom.\n")
        f.write("//! Written by tools/pack.py.\n\npub type Cell = ([u16; 4], f32);\n\n/// Texels along each side of a sheet.\npub const SHEET: f32 = 2048.0;\n")
        for k, s in enumerate((sheet, twigs)):
            f.write(f"\n// sheet {k}\n")
            for group in dict.fromkeys(g for g, _, _ in s.items):
                cells = ", ".join(f"([{x}, {y}, {w}, {h}], {foot:.3f})" for g, (x, y, w, h), foot in s.items if g == group)
                f.write(f"pub const {group}: &[Cell] = &[{cells}];\n")


def app():
    total = 0
    for path in sorted(OUT.glob("**/*.jpg")):
        kind = path.stem[-1]
        x = np.asarray(Image.open(path).convert("RGB"), float)
        x = lin(x) if kind == "c" else x
        x = (x[::2, ::2] + x[1::2, ::2] + x[::2, 1::2] + x[1::2, 1::2]) / 4
        to = HERE.parent / "app/assets" / path.relative_to(OUT)
        to.parent.mkdir(parents=True, exist_ok=True)
        plant = path.stem.startswith("plants")
        image(srgb(x) if kind == "c" else x).save(to, quality=80 if plant else 74, subsampling=0 if plant or kind != "c" else 2, optimize=True)
        total += to.stat().st_size
    print(f"app: {total / 1e6:.1f} MB")


if __name__ == "__main__":
    OUT.mkdir(exist_ok=True)
    jobs = {"ground": ground, "plants": plants, "app": app}
    for name in [n for n in sys.argv[1:] if n in jobs] or jobs:
        jobs[name]()
