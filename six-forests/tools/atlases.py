"""Packs the scans in work/ into the pictures the page loads: ../assets/{bark,ground,leaf}_{c,n,m}.jpg

    python3 atlases.py              all three
    python3 atlases.py leaf         only one

_c is colour. _n is normal x, normal y and roughness (leaves: how much light shines through).
_m is height and occlusion (leaves: the cut-out, and what is twig). Cells are numbered row by row from the top left.
"""

import json
import math
import random
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageFilter

import needles

HERE = Path(__file__).resolve().parent
WORK, PAINTED, OUT = HERE / "work", HERE / "painted", HERE.parent / "assets"
S = 1024  # pixels along the side of a cell
GREY = np.array([0.3, 0.59, 0.11])
R = random.Random(7)


def lin(c):
    return (c / 255.0) ** 2.2


def srgb(c):
    return np.clip(c, 0, 1) ** (1 / 2.2) * 255


def picture(path, mode="RGB"):
    x = Image.open(path)
    if x.mode in ("I;16", "I"):
        x = Image.fromarray((np.asarray(x, float) / 257).astype("uint8"))
    return x.convert(mode)


def pixels(path, mode="RGB"):
    x = picture(path, mode)
    return np.asarray(x if x.size == (S, S) else x.resize((S, S), Image.LANCZOS), float)


def enlarge(x):
    return np.asarray(Image.fromarray(x.copy()).resize((S, S), Image.BICUBIC), float)


def stretch(h):
    lo, hi = np.percentile(h, [1, 99])
    return np.clip((h - lo) / (hi - lo + 1e-6), 0, 1) * 255


def brightness(d):
    return np.asarray(Image.fromarray(d.astype("uint8")).convert("L"), float)


class Atlas:
    def __init__(self, name, cols, rows, half_normals=False):
        self.name, self.cols, self.half_normals = name, cols, half_normals
        self.maps = [Image.new("RGB", (cols * S, rows * S), f) for f in ((128, 128, 128), (128, 128, 200), (128, 255, 0))]

    def put(self, cell, *maps):
        for sheet, x in zip(self.maps, maps):
            sheet.paste(Image.fromarray(np.clip(x, 0, 255).astype("uint8")), (cell % self.cols * S, cell // self.cols * S))

    def save(self, *quality):
        if self.half_normals:
            w, h = self.maps[1].size
            self.maps[1] = self.maps[1].resize((w // 2, h // 2), Image.LANCZOS)
        for sheet, k, q in zip(self.maps, "cnm", quality):
            path = OUT / f"{self.name}_{k}.jpg"
            sheet.save(path, quality=q, subsampling=2 if k == "c" else 0, optimize=True)
            print(path.name, path.stat().st_size >> 10, "KB")


def pack(colour, normal, rough, height, occlusion):
    return colour, np.dstack([normal[..., 0], normal[..., 1], rough]), np.dstack([height, occlusion, occlusion * 0])


def grade(d, target, k):
    """Moves the mean colour towards the target: k=1 all the way, less keeps some of the scan's own hue."""
    c = lin(d)
    mean = c.reshape(-1, 3).mean(0)
    gain = np.array(target) / mean
    gain = gain**k * (np.dot(target, GREY) / np.dot(mean * gain**k, GREY))
    return srgb(c * gain)


# ---------------------------------------------------------------- bark, wood, rock and soil


def surface(name, target=None, k=0.6, flatten=False):
    d, n, r, h, a = [pixels(WORK / f"{name}_{x}.jpg", "RGB" if x in "dn" else "L") for x in "dnrha"]
    if flatten:  # take out broad light and dark bands, so that the bark repeats without stripes
        c = lin(d)
        small = [Image.fromarray(c[..., i].astype("float32")).resize((8, 8), Image.BOX) for i in range(3)]
        broad = np.dstack([np.asarray(x.resize((S, S), Image.BICUBIC)) for x in small])
        d = srgb(c * (c.reshape(-1, 3).mean(0) / np.maximum(broad, 0.01)) ** 0.8)
    if target:
        d = grade(d, target, k)
    return pack(d, n, r, stretch(h), a)


def model(name):
    d, n, arm = [pixels(WORK / name / "textures" / f"{name}_{x}_1k.jpg") for x in ("diff", "nor_gl", "arm")]
    return pack(d, n, arm[..., 1], stretch(brightness(d)), arm[..., 0])


def cut(name, box, maps):
    """The part of a model's texture sheet that meshes.mjs gave a cell of its own."""
    x, y, k = json.loads((WORK / "boxes.json").read_text())[box]
    for f, mode in maps:
        sheet = picture(WORK / name / "textures" / f"{name}_{f}.jpg", mode)
        w = sheet.size[0]
        part = sheet.crop((int(x * w), int(y * w), int((x + k) * w), int((y + k) * w)))
        yield np.asarray(part.resize((S, S), Image.LANCZOS), float)


def rock(box):
    d, n, r = cut("rock_moss_set_01", box, (("diff_4k", "RGB"), ("nor_gl_4k", "RGB"), ("rough_4k", "L")))
    d = grade(d, (0.15, 0.142, 0.12), 0.75)
    h = brightness(d)
    return pack(d, n, r, stretch(h), h * 0 + 255)


def boulder():
    d, n, arm = cut("namaqualand_boulder_05", "boulder", (("diff_1k", "RGB"), ("nor_gl_1k", "RGB"), ("arm_1k", "RGB")))
    d = grade(d, (0.20, 0.195, 0.185), 0.9)
    return pack(d, n, arm[..., 1], stretch(brightness(d)), arm[..., 0])


def plated_pine():
    f = lambda kind, mode: pixels(WORK / "Bark004" / f"{kind}.jpg", mode)
    h = stretch(f("Displacement", "L"))
    return pack(grade(f("Color", "RGB"), (0.215, 0.165, 0.135), 0.55), f("NormalGL", "RGB"), f("Roughness", "L"), h, np.clip(150 + h * 0.6, 0, 255))


def birch():
    """Painted marks (height, shade, normal x, normal y) over the fine relief of scanned sycamore."""
    b = np.asarray(Image.open(PAINTED / "birch_bark.png"))
    top = (0, 0, S, S)  # the sycamore scan is twice as tall as it is wide
    fine = np.asarray(picture(WORK / "japanese_sycamore_d.jpg", "L").crop(top), float)
    fine = fine / np.asarray(Image.fromarray(fine.astype("uint8")).filter(ImageFilter.GaussianBlur(40)), float)
    n = np.asarray(picture(WORK / "japanese_sycamore_n.jpg").crop(top), float)
    h, white = enlarge(b[..., 0]), np.clip((enlarge(b[..., 1]) / 255 - 0.1) / 0.8, 0, 1)[..., None]
    c = lin(np.array([58, 50, 46.0])) * (1 - white) + lin(np.array([232, 224, 208.0])) * white
    curl = np.clip(((fine.clip(0, 2) * 127).astype("uint8").astype(float) - 150) / 60, 0, 1)[..., None]
    c = c * np.clip(fine, 0.6, 1.35)[..., None]
    c = c * (1 - curl * 0.35) + c * np.array([1.05, 0.8, 0.55]) * curl * 0.35
    relief = np.dstack([enlarge(b[..., 2 + i]) * 0.8 + (n[..., i] - 128) * 0.8 + 25 for i in (0, 1)])
    return pack(srgb(c), relief, 200 - 60 * white[..., 0], h, h * 0 + 255)


def bark():
    a = Atlas("bark", 4, 4)
    a.put(0, *surface("metasequoia_bark", (0.20, 0.088, 0.05), 0.7))
    a.put(1, *surface("pine_bark", (0.105, 0.09, 0.075), 0.95))
    a.put(2, *birch())
    a.put(3, *surface("sakura_bark", (0.13, 0.082, 0.066), 0.4))
    a.put(4, *rock("rock0"))
    a.put(5, *surface("rough_wood", (0.20, 0.155, 0.105), 0.5))
    a.put(6, *surface("bark_willow_02", (0.17, 0.14, 0.115), 0.5))
    a.put(7, *surface("tree_bark_03", (0.16, 0.13, 0.1), 0.7))
    a.put(8, *rock("rock1"))
    a.put(9, *model("tree_stump_01"))
    a.put(10, *model("dead_tree_trunk"))
    a.put(11, *rock("rock2"))
    a.put(12, *plated_pine())
    a.put(13, *surface("bark_brown_01", (0.155, 0.128, 0.10), 0.75, flatten=True))
    a.put(14, *surface("chinese_hackberry_bark", (0.235, 0.225, 0.20), 0.8, flatten=True))
    a.put(15, *boulder())
    a.save(82, 75, 70)


def ground():
    a = Atlas("ground", 3, 2)
    for i, name in enumerate("leaves_forest_ground leafy_grass forest_leaves_02 rock_face_03 rocky_trail forest_leaves_04".split()):
        a.put(i, *surface(name))
    a.save(82, 78, 72)


# ---------------------------------------------------------------- foliage
# A sprite is one scanned leaf or shoot with its stem down: [colour, cut-out, normal].


def turn_normals(n, deg):
    q = np.asarray(n.rotate(deg, expand=True, resample=Image.BICUBIC, fillcolor=(128, 128, 255)), float) / 127.5 - 1
    t = math.radians(deg)
    x, y = q[..., 0].copy(), q[..., 1].copy()
    q[..., 0] = x * math.cos(t) - y * math.sin(t)
    q[..., 1] = x * math.sin(t) + y * math.cos(t)
    return Image.fromarray(((q + 1) * 127.5).clip(0, 255).astype("uint8"))


def turn(sprite, deg):
    if deg == 0:
        return sprite
    c, a, n = sprite
    return [c.rotate(deg, expand=True, resample=Image.BICUBIC), a.rotate(deg, expand=True, resample=Image.BICUBIC), turn_normals(n, deg)]


def leaves(name, cols=1, rows=1, deg=0, cells=None):
    """Cuts a scanned sheet into its leaves. deg turns them stem down."""
    c, a, n = [picture(WORK / name / f"{k}.jpg", m) for k, m in (("Color", "RGB"), ("Opacity", "L"), ("NormalGL", "RGB"))]
    w, h = c.size
    out = []
    for x0, y0, x1, y1 in cells or [(i / cols, j / rows, (i + 1) / cols, (j + 1) / rows) for j in range(rows) for i in range(cols)]:
        cell = (int(x0 * w), int(y0 * h), int(x1 * w), int(y1 * h))
        used = a.crop(cell).point(lambda v: 255 * (v > 90)).getbbox()
        if used:
            out.append(turn([z.crop(cell).crop(used) for z in (c, a, n)], deg))
    return out


def shoots(*ids):
    out = []
    for i in ids:
        c = Image.open(WORK / "shoots" / f"{i:02}_c.png").convert("RGBA")
        out.append([c.convert("RGB"), c.getchannel("A"), Image.open(WORK / "shoots" / f"{i:02}_n.png").convert("RGB")])
    return out


def mirrored(sprites):
    out = []
    for sprite in sprites:
        c, a, n = [z.transpose(Image.FLIP_LEFT_RIGHT) for z in sprite]
        n = np.asarray(n).copy()
        n[..., 0] = 255 - n[..., 0]
        out.append([c, a, Image.fromarray(n)])
    return out


def even(sprites):
    """Evens out colour between leaf sets but keeps veins and blemishes. The page tints each species itself."""
    out = []
    for c, a, n in sprites:
        q = lin(np.asarray(c, float))
        gain = (np.array([0.16, 0.16, 0.05]) * 1.2 / q[np.asarray(a) > 128].mean(0)) ** 0.85
        out.append([Image.fromarray(np.clip(srgb(q * gain), 0, 255).astype("uint8")), a, n])
    return out


def blur(z, r):
    for axis in (0, 1):
        q = np.cumsum(np.pad(z, [(r + 1, r) if i == axis else (0, 0) for i in (0, 1)], mode="edge"), axis=axis)
        z = (np.take(q, range(2 * r + 1, q.shape[axis]), axis) - np.take(q, range(0, q.shape[axis] - 2 * r - 1), axis)) / (2 * r + 1)
    return z


class Spray:
    """A cell of foliage, built up from the back: linear colour, cut-out, normals, and what is twig."""

    def __init__(self, cut=0.3):
        self.cut = cut
        self.c, self.a, self.t = np.zeros((S, S, 3)), np.zeros((S, S)), np.zeros((S, S))
        self.n = np.full((S, S, 3), 128.0)
        self.n[..., 2] = 255

    def stamp(self, sprite, x, y, length, deg, shade=1, tilt=(0, 0), shadow=0.5, hue=(1, 1, 1), anchor=1.0):
        """Lays one sprite down. (x, y) is where its stem attaches; anchor=.5 means its middle."""
        k = length / sprite[0].size[1]
        w, h = max(3, int(sprite[0].size[0] * k)), max(3, int(length))
        c, a, n = turn([z.resize((w, h), Image.LANCZOS) for z in sprite], deg)
        W, H = c.size
        t = math.radians(deg)
        px, py = int(x - math.sin(t) * h * (anchor - 0.5) - W / 2), int(y - math.cos(t) * h * (anchor - 0.5) - H / 2)
        x0, y0, x1, y1 = max(px, 3), max(py, 3), min(px + W, S - 3), min(py + H, S - 3)
        if x1 - x0 < 4 or y1 - y0 < 4:
            return
        here = np.s_[y0:y1, x0:x1]
        part = lambda z: np.asarray(z, float)[y0 - py : y1 - py, x0 - px : x1 - px]
        a = np.clip((part(a) / 255 - self.cut) / 0.4, 0, 1)
        if shadow:  # falls a little below the leaf, on what is already there
            soft = Image.fromarray((np.pad(a, 14) * 255).astype("uint8")).filter(ImageFilter.GaussianBlur(6))
            g = np.asarray(soft, float) / 255
            m = np.zeros((S + 60, S + 60))
            m[y0 + 12 : y0 + 12 + g.shape[0], x0 + 16 : x0 + 16 + g.shape[1]] = g
            around = np.s_[max(y0 - 6, 0) : min(y1 + 16, S), max(x0 - 12, 0) : min(x1 + 12, S)]
            self.c[around] *= (1 - shadow * m[20 : 20 + S, 30 : 30 + S][around])[..., None]
        e, n = a[..., None], part(n)
        n = np.dstack([n[..., 0] + tilt[0] * 90, n[..., 1] + tilt[1] * 90, n[..., 2]])
        self.c[here] = self.c[here] * (1 - e) + lin(part(c)) * np.array(hue) * shade * e
        self.n[here] = self.n[here] * (1 - e) + n * e
        self.a[here] = np.maximum(self.a[here], a)
        self.t[here] *= 1 - a

    def twig(self, points, w0, w1):
        yy, xx = np.mgrid[0:S, 0:S]
        for i, ((ax, ay), (bx, by)) in enumerate(zip(points[:-1], points[1:])):
            w = (w0 + (w1 - w0) * i / len(points)) / 2
            x0, y0 = int(max(0, min(ax, bx) - w - 2)), int(max(0, min(ay, by) - w - 2))
            x1, y1 = int(min(S, max(ax, bx) + w + 3)), int(min(S, max(ay, by) + w + 3))
            X, Y = xx[y0:y1, x0:x1], yy[y0:y1, x0:x1]
            dx, dy = bx - ax, by - ay
            length = math.hypot(dx, dy) + 1e-6
            u = np.clip(((X - ax) * dx + (Y - ay) * dy) / length / length, 0, 1)
            ex, ey = X - ax - u * dx, Y - ay - u * dy
            d = np.hypot(ex, ey)
            inside = d < w
            grain = 0.8 + 0.4 * np.random.RandomState(i).rand(*d.shape)[..., None]
            c = lin(np.array([92, 72, 56.0])) * (1.1 - 0.6 * (d / w)[..., None] ** 2) * grain
            n = np.dstack([128 + ex / w * 110, 128 - ey / w * 110, d * 0 + 160])
            for sheet, v in ((self.c, c), (self.n, n), (self.a, d * 0 + 1), (self.t, d * 0 + 1)):
                sheet[y0:y1, x0:x1][inside] = v[inside]

    def out(self, neutral=None, thin=230, soft=0):
        """neutral: divide by the mean leaf colour, so that the page can tint it. soft: how far to even out light and dark."""
        solid, c = self.a > 0.5, self.c.copy()
        if soft:
            mean, light = c[solid].mean(0), c @ GREY
            c = c * ((np.maximum(light, 1e-4) / (mean @ GREY)) ** -soft)[..., None]
            c = c * (1 - soft * 0.7) + (mean / (mean @ GREY) * (c @ GREY)[..., None]) * soft * 0.7
        if neutral:
            leaf = solid & (self.t < 0.5)
            c = np.where((self.t > 0.5)[..., None], c, c / c[leaf].mean(0) * 0.4)
        # carry the colour out past the edges, so that smaller mip levels stay clean
        inner, weight = np.where(solid[..., None], c, 0), solid.astype(float)
        outer, done = np.zeros_like(inner), np.zeros_like(weight)
        for r in (2, 6, 18):
            w = blur(weight, r)
            v = np.dstack([blur(inner[..., i], r) for i in range(3)])
            new = (done < 1e-3) & (w > 1e-3)
            outer[new] = (v / np.maximum(w, 1e-4)[..., None])[new]
            done[new] = 1
        outer[done < 0.5] = c[solid].mean(0)
        c = np.where((self.a > 0.35)[..., None], c, outer)
        return srgb(c), np.dstack([self.n[..., 0], self.n[..., 1], np.where(self.t > 0.5, 20, thin)]), np.dstack([self.a * 255, self.t * 255, self.a * 0])


def drawn(maps):
    s = Spray()
    s.c, s.a, s.n, s.t = maps
    return s


def bough(sprites, count, size, var=0.35, reach=1.0):
    """Broad leaves on a forking twig."""
    s = Spray()
    main = [(512 + 30 * math.sin(i / 9 * 3), 1022 - i * 88) for i in range(10)]
    s.twig(main, 12, 4)
    ends = []
    for i in range(12):
        t = i / 12
        x, y = main[min(9, int(t * 9))]
        side = 1 if i & 1 else -1
        length = (200 + R.random() * 230) * (1 - t * 0.45) * reach
        a = math.radians(52 + R.uniform(-14, 14) - t * 20)
        ex, ey = x + side * math.sin(a) * length, y - math.cos(a) * length * 0.9
        s.twig([(x, y), ((x + ex) / 2 + side * 8, (y + ey) / 2 + 14), (ex, ey)], 6, 2.5)
        ends.append((x, y, ex, ey))
    ends.append((512, 480, 512, 140))
    for i in range(count):
        ax, ay, bx, by = R.choice(ends)
        t = 0.12 + 0.95 * math.sqrt(R.random())
        x = ax + (bx - ax) * t + R.gauss(0, 16)
        y = ay + (by - ay) * t + R.gauss(0, 16)
        length = size * R.uniform(1 - var, 1 + var)
        deg = math.degrees(math.atan2(-(bx - ax), -(by - ay))) + R.gauss(0, 52)
        m = length + 4
        x, y = min(max(x, m), S - m), min(max(y, m), S - 6)
        leaf = R.choice(sprites)
        shade = (0.42 + 0.72 * (i / count) ** 0.8) * R.uniform(0.82, 1.15)
        s.stamp(leaf, x, y, length, deg, shade, (R.uniform(-0.5, 0.5), R.uniform(-0.5, 0.5)), 0.42, (R.uniform(0.9, 1.14), 1, R.uniform(0.85, 1.1)))
    return s


def spruce(large, small):
    """A flat branch end: side shoots in pairs, each with its own smaller shoots."""
    s = Spray(0.42)
    main = [(512 + 8 * math.sin(i * 0.8), 1022 - i * 92) for i in range(11)]
    large, small = large + mirrored(large), small + mirrored(small)
    for q in (0, 1, 2):
        if q == 1:
            s.twig(main, 12, 4)
        step = 62 if q else 48
        for i in range(21):
            t = i / 21
            y = 1006 - t * 810
            side = 1 if i & 1 else -1
            length = (450 - 290 * t**1.15) * R.uniform(0.86, 1.1) * (0.72 if i < 2 else 1)
            a = math.radians(60 - t * 20 + R.uniform(-7, 7))
            shade = (0.5, 0.8, 1.06)[q] * R.uniform(0.85, 1.12)
            hue = (R.uniform(0.92, 1.1), 1, R.uniform(0.88, 1.05))
            if q == 1 or length < 230:
                s.stamp(R.choice(large if length > 230 else small), 512, y, length, -side * math.degrees(a), shade, (side * 0.2, R.uniform(-0.1, 0.25)), 0.4, hue)
            for m in range(int(length / step)):  # short shoots crowding along each side branch
                f = (m + R.random()) / (length / step)
                shoot = R.choice(small)
                x1, y1 = 512 + side * math.sin(a) * length * f * 0.93, y - math.cos(a) * length * f * 0.93 + 10 * math.sin(f * 3)
                l1, deg = R.uniform(96, 140) * (1.12 - 0.4 * f), -side * (math.degrees(a) + R.uniform(-46, 40))
                s.stamp(shoot, x1, y1, l1, deg, shade * R.uniform(0.85, 1.1), (side * 0.15, R.uniform(-0.2, 0.3)), 0.3, hue)
        s.stamp(R.choice(small), 512, 225, 215, R.uniform(-5, 5), 1.08 if q else 0.6)
    return s


def strands(sprites, count, size):
    """Hanging willow shoots with narrow leaves, tip upwards in the picture."""
    s = Spray(0.35)
    for k, (x0, x1, top) in enumerate([(330, 250, 70), (690, 790, 120), (512, 500, 12)]):
        p = [(x0 + (x1 - x0) * (i / 9) ** 1.3 + 14 * math.sin(i * 0.9 + k * 2), 1022 - (1010 - top) * i / 9) for i in range(10)]
        s.twig(p, 8, 2.5)
        for i in range(count):
            t = 0.04 + 0.95 * i / count
            j = min(8, int(t * 9))
            f = t * 9 - j
            x, y = p[j][0] + (p[j + 1][0] - p[j][0]) * f, p[j][1] + (p[j + 1][1] - p[j][1]) * f
            side = 1 if i & 1 else -1
            leaf = R.choice(sprites)
            length, deg = size * R.uniform(0.7, 1.15) * (1 - 0.35 * t), -side * (34 + R.uniform(-14, 16))
            s.stamp(leaf, x, y, length, deg, R.uniform(0.65, 1.12), (side * 0.4, R.uniform(-0.2, 0.3)), 0.4)
    return s


def bare():
    """A fan of leafless twigs."""
    s = Spray()

    def grow(x, y, a, length, w, depth):
        n = max(3, int(length / 42))
        p = [(x, y)]
        for _ in range(n):
            a += R.uniform(-0.17, 0.17)
            x += math.sin(a) * length / n
            y -= math.cos(a) * length / n
            p.append((x, y))
        forks = []
        if depth < 3:
            for i in range(1, n + 1):
                if R.random() < (0.95 if depth < 2 else 0.55):
                    side = 1 if i & 1 else -1
                    forks.append((*p[i], a + side * R.uniform(0.45, 0.95), length * R.uniform(0.34, 0.58) * (1.1 - 0.5 * i / n), max(w * 0.6, 2.4), depth + 1))
        for fork in forks:
            grow(*fork)
        s.twig(p, w, max(w * 0.45, 2.2))

    grow(512, 1022, 0, 930, 13, 0)
    return s


def single(sprites, size=226, hue=(1, 1, 1)):
    """Sixteen leaves, four by four, for the forest floor."""
    s = Spray()
    for i in range(16):
        q = sprites[i % len(sprites)]
        s.stamp(q, i % 4 * 256 + 128, i // 4 * 256 + 128, min(size, size * q[0].size[1] / q[0].size[0]), 0, 1, shadow=0, anchor=0.5, hue=hue)
    return s


def fern():
    c, n, a = lin(pixels(WORK / "fern_02/textures/fern_02_diff_1k.jpg")), pixels(WORK / "fern_02/textures/fern_02_nor_gl_1k.jpg"), pixels(WORK / "fern_02/alpha.png", "L")
    return srgb(c / c[a > 128].mean(0) * 0.4), np.dstack([n[..., 0], n[..., 1], a * 0 + 215]), np.dstack([a, a * 0, a * 0])


def painted(name):
    """Drawn by code in an earlier version of the page: shade, twig, hue and cut-out, with normals beside it."""
    c, n = [np.asarray(Image.open(PAINTED / f"{name}_{k}.png")) for k in "cn"]
    return enlarge(c[..., :3]), enlarge(n[..., :3]), np.dstack([enlarge(c[..., 3]), enlarge(c[..., 1]), np.zeros((S, S))])


def leaf():
    a = Atlas("leaf", 4, 6, half_normals=True)
    conifer = leaves("LeafSet019", deg=-90, cells=[(0, 0, 1, 0.28), (0, 0.29, 1, 0.61), (0, 0.62, 1, 1)])
    maple = leaves("LeafSet010", 2, 2) + leaves("LeafSet021", 4, 2)[:4]
    oval, round_, shrub = leaves("LeafSet014", 3, 2), leaves("LeafSet024", 3, 3)[:6], leaves("LeafSet001", 3, 2)
    yellow, brown = leaves("LeafSet007", 2, 3, 90), leaves("LeafSet011", 3, 2)
    red = [[z.crop((0, 0, z.size[0], int(z.size[1] * 0.74))) for z in q] for q in leaves("LeafSet028", 4, 4, 90)]
    # The order matters: the sprays take turns at the same random numbers.
    a.put(0, *drawn(needles.feathers(S, lin, seed=9, side=12, l0=470, l1=170, ang=60, nl=(15, 23), gap=4.6, sub=27, droop=0.25)).out(1, 185, 0.2))  # redwood
    a.put(2, *bough(even(maple), 185, 150, reach=1.08).out(1))
    a.put(3, *bough(even(oval + round_), 380, 84, reach=1.08).out(1))  # birch
    a.put(4, *drawn(needles.feathers(S, lin, seed=5, side=10, l0=400, l1=150, ang=56, nl=(13, 20), gap=4.4, sub=30, droop=0.45)).out(1, 215, 0.2))  # cypress
    a.put(5, *painted("blossom"))
    a.put(6, *fern())
    a.put(7, *bough(even(shrub + round_), 250, 104, reach=1.08).out(1))  # shrubs
    a.put(8, *painted("moss"))
    a.put(9, *painted("reed"))
    a.put(10, *painted("flower"))
    a.put(11, *painted("lily"))
    a.put(12, *single(red).out())
    a.put(13, *single(yellow + brown + [oval[0], round_[0], brown[3], brown[0]]).out())
    a.put(14, *single(conifer, 246, hue=(2.6, 0.62, 0.55)).out())
    a.put(15, *painted("petal"))
    a.put(16, *drawn(needles.tufts(S, lin)).out(1, 175, 0.25))  # pine
    a.put(1, *spruce(shoots(7, 9, 13, 43, 57, 28), shoots(3, 6, 18, 19, 24, 25, 26, 29, 33, 45, 49, 55, 61, 62, 63, 64)).out(1, 140, 0.3))
    a.put(17, *bough(even(leaves("LeafSet016", 3, 2)), 165, 150, reach=1.08).out(1))  # oak
    a.put(18, *bough(even(leaves("LeafSet015", 3, 2)[:3] + leaves("LeafSet018", 3, 1) + leaves("LeafSet006", 2, 3, 90)), 290, 112, reach=1.1).out(1))  # beech, keyaki
    a.put(19, *strands(even(leaves("LeafSet013", 6, 1)), 44, 165).out(1))  # willow
    a.put(20, *bough(even(leaves("LeafSet004", 3, 2) + leaves("LeafSet023", 2, 3, 90)), 280, 112, reach=1.1).out(1))  # aspen, alder
    a.put(21, *bough(even(leaves("LeafSet002", 3, 2)), 74, 240, 0.3, reach=0.95).out(1))  # rowan
    a.put(22, *bare().out())
    a.put(23, *single(leaves("LeafSet012", 2, 4, 90) + leaves("LeafSet030", 4, 4, 90)[:7] + leaves("LeafSet008", 2, 3, 90)[3:4]).out())
    a.save(84, 76, 72)


if __name__ == "__main__":
    for name in sys.argv[1:] or ("bark", "ground", "leaf"):
        {"bark": bark, "ground": ground, "leaf": leaf}[name]()
