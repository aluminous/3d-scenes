"""Draws the sprays that no scan offered, needle by needle: pine tufts, and the flat plumes of redwood and bald cypress.

Both return linear colour, cut-out, normals and what is twig, each S pixels square. They draw at K times the size and shrink.
"""

import math
import random

import numpy as np
from PIL import Image, ImageDraw


def tufts(S, lin, seed=11, K=2):
    """Scots pine: paired needles spiralling round each shoot, tufts at the ends of bare crooked twigs."""
    R = random.Random(seed)
    W = S * K
    C = Image.new("RGB", (W, W))
    A = Image.new("L", (W, W))
    N = Image.new("RGB", (W, W), (128, 128, 255))
    T = Image.new("L", (W, W))
    dr = [ImageDraw.Draw(q) for q in (C, A, N, T)]

    def seg(p, w, c, n, t):
        q = [(x * K, y * K) for x, y in p]
        for d, f in zip(dr, (c, 255, n, t)):
            d.line(q, fill=f, width=max(1, round(w * K)), joint="curve")

    def twig(p, w0, w1):
        for i in range(len(p) - 1):
            w = w0 + (w1 - w0) * i / (len(p) - 1)
            v = R.uniform(0.8, 1.15)
            seg(p[i : i + 2], w, tuple(int(c * v) for c in (104, 78, 58)), (128, 128, 235), 255)
            seg(
                [(p[i][0] - w * 0.2, p[i][1]), (p[i + 1][0] - w * 0.2, p[i + 1][1])],
                w * 0.35,
                tuple(int(min(255, c * v * 1.25)) for c in (120, 92, 70)),
                (90, 140, 220),
                255,
            )

    def shoot(x, y, a, L, sh):
        # a is the heading, 0 is up
        bend = R.uniform(-0.35, 0.35)
        pts = [(x, y)]
        h = a
        for i in range(8):
            h += bend / 8
            pts.append((pts[-1][0] + math.sin(h) * L / 8, pts[-1][1] - math.cos(h) * L / 8))
        ns = []
        for i in range(int(L * 0.46)):
            f = R.random() ** 0.85
            j = min(7, int(f * 8))
            u = f * 8 - j
            px = pts[j][0] + (pts[j + 1][0] - pts[j][0]) * u
            py = pts[j][1] + (pts[j + 1][1] - pts[j][1]) * u
            hd = a + bend * f
            th = math.radians(R.uniform(34, 66) * (1 - 0.55 * f**3))
            ph = R.uniform(0, 6.283)
            ln = R.uniform(62, 104) * (1 - 0.20 * f) * (0.8 if f < 0.1 else 1)
            ns.append((math.sin(th) * math.sin(ph), px, py, hd, th, ph, ln))
        ns.sort(key=lambda q: q[0])
        done = False
        for z, px, py, hd, th, ph, ln in ns:
            if z > -0.05 and not done:
                twig(pts, 5, 3)
                done = True
            sx = math.sin(th) * math.cos(ph)
            ax = math.cos(th)
            for pr in (-1, 1):  # needles come in twos
                e = sx + pr * 0.045
                dx = math.cos(hd) * e + math.sin(hd) * ax
                dy = math.sin(hd) * e - math.cos(hd) * ax
                cx = math.cos(hd) * sx * 0.12
                cy = math.sin(hd) * sx * 0.12
                m = (px + dx * ln * 0.5 + cx * ln * 0.3, py + dy * ln * 0.5 + cy * ln * 0.3 - 1)
                q = (px + dx * ln - cx * ln * 0.4, py + dy * ln - cy * ln * 0.4)
                v = (0.20 + 0.80 * (z * 0.5 + 0.5) ** 1.3) * sh * R.uniform(0.62, 1.35)
                g = R.uniform(0.92, 1.08)
                for s, (p0, p1, k) in enumerate((((px, py), m, 0.42), (m, q, 1.32))):
                    c = tuple(int(np.clip(255 * (b * v * k) ** (1 / 2.2), 0, 255)) for b in (0.30 * g, 0.42, 0.24 / g))
                    l = math.hypot(dx, dy) + 1e-3
                    nx, ny = -dy / l, dx / l
                    sd = 1 if R.random() < 0.5 else -1
                    seg([p0, p1], 2.4 if s == 0 else 1.9, c, (int(128 + nx * sd * 62), int(128 - ny * sd * 62 - z * 20), 225), 0)

    # bare wood, then a pompom of shoots at the end of every twig; the ones behind are darker
    main = [(512 + 26 * math.sin(i * 0.6 + 0.4), 1022 - i * 75) for i in range(11)]
    ends = []
    for i in range(9):
        t = 0.10 + 0.80 * i / 9
        j = min(9, int(t * 10))
        x, y = main[j]
        s = 1 if i & 1 else -1
        l = (265 + R.random() * 120) * (1 - t * 0.5)
        a = math.radians(58 - t * 28 + R.uniform(-8, 8))
        m = (x + s * math.sin(a) * l * 0.5 + s * 6, y - math.cos(a) * l * 0.5 + 16)
        e = (x + s * math.sin(a) * l, y - math.cos(a) * l - 10)
        ends.append(([(x, y), m, e], s * a * 0.72, t))
    ends.append(([main[8], main[9], main[10]], 0, 0.95))

    def pom(e, a, sh, n, lo, hi):
        for k in range(n):
            u = (k + 0.5) / n * 2 - 1
            o = R.uniform(0, 26)
            aa = a + u * 1.05 + R.uniform(-0.16, 0.16)
            shoot(e[0] - math.sin(aa) * o, e[1] + math.cos(aa) * o + R.uniform(-8, 8), aa, R.uniform(lo, hi) * (1 - 0.22 * abs(u)), sh * R.uniform(0.86, 1.1))

    for p, a, t in ends:
        x, y = p[2]
        pom((x + R.uniform(-46, 46), y + R.uniform(10, 60)), a * 0.6, 0.42, 4, 74, 112)
    twig(main, 13, 5)
    for p, a, t in ends:
        twig(p, 7, 4)
    for p, a, t in ends:
        pom(p[2], a, 1.0, 5, 92, 136)
    for p, a, t in ends:
        if R.random() < 0.6:
            x, y = p[1]
            shoot(x, y, a * 0.4 + R.uniform(-0.3, 0.3), R.uniform(70, 100), 0.8)
    dn = lambda q: np.asarray(q.resize((S, S), Image.BOX), float)
    a = dn(A) / 255
    c = lin(dn(C))
    c = np.where(a[..., None] > 0.02, c / np.maximum(a, 0.02)[..., None] ** 2.2, c)
    return np.clip(c, 0, 1.5), a, dn(N), dn(T) / 255 / np.maximum(a, 0.02)


def feathers(S, lin, seed=5, K=2, side=11, l0=430, l1=150, ang=58, nl=(13, 20), gap=4.2, sub=26, droop=0.35, fill=2):
    """Bald cypress and redwood: flat sprays with two rows of soft needles."""
    R = random.Random(seed)
    W = S * K
    C = Image.new("RGB", (W, W))
    A = Image.new("L", (W, W))
    N = Image.new("RGB", (W, W), (128, 128, 255))
    T = Image.new("L", (W, W))
    dr = [ImageDraw.Draw(q) for q in (C, A, N, T)]

    def seg(p, w, c, n, t):
        q = [(x * K, y * K) for x, y in p]
        for d, f in zip(dr, (c, 255, n, t)):
            d.line(q, fill=f, width=max(1, round(w * K)), joint="curve")

    def wood(p, w0, w1):
        for i in range(len(p) - 1):
            w = w0 + (w1 - w0) * i / (len(p) - 1)
            v = R.uniform(0.8, 1.15)
            seg(p[i : i + 2], w, tuple(int(c * v) for c in (100, 76, 56)), (128, 128, 235), 255)

    def path(x, y, a, L, bend, n=7):
        p = [(x, y)]
        h = a
        for i in range(n):
            h += bend / n
            p.append((p[-1][0] + math.sin(h) * L / n, p[-1][1] - math.cos(h) * L / n))
        return p

    def at(p, f):
        n = len(p) - 1
        j = min(n - 1, int(f * n))
        u = f * n - j
        (x0, y0), (x1, y1) = p[j], p[j + 1]
        return x0 + (x1 - x0) * u, y0 + (y1 - y0) * u, math.atan2(x1 - x0, -(y1 - y0))

    def plume(x, y, a, L, sh):
        p = path(x, y, a, L, R.uniform(-0.25, 0.25) + droop * (1 if math.sin(a) > 0 else -1) * 0.6, 5)
        tilt = R.uniform(-1, 1)
        hue = R.uniform(0.88, 1.12)
        n = int(L / gap)
        for i in range(n):
            f = (i + 0.5) / n
            px, py, h = at(p, f)
            ln = R.uniform(*nl) * math.sin(math.pi * (0.16 + 0.80 * f)) ** 0.55
            for s in (-1, 1):
                b = h + s * (math.radians(62) * (1 - 0.45 * f) + R.uniform(-0.13, 0.13))
                dx, dy = math.sin(b), -math.cos(b)
                v = sh * R.uniform(0.70, 1.22) * (1 + 0.22 * s * tilt)
                g = hue * R.uniform(0.96, 1.04)
                for k, (u0, u1) in enumerate(((0, 0.55), (0.5, 1))):
                    c = tuple(int(np.clip(255 * (q * v * (0.78 if k == 0 else 1.08)) ** (1 / 2.2), 0, 255)) for q in (0.36 * g, 0.42, 0.20 / g))
                    seg(
                        [(px + dx * ln * u0, py + dy * ln * u0), (px + dx * ln * u1, py + dy * ln * u1)],
                        2.0 if k == 0 else 1.5,
                        c,
                        (int(128 + s * tilt * 48 + dx * 18), int(128 - dy * 18), 225),
                        0,
                    )
        if L > 40:
            wood(p, 2.2, 1.2)

    main = path(512, 1023, R.uniform(-0.05, 0.05), 885, R.uniform(-0.12, 0.12), 12)
    for q in range(fill):
        last = q == fill - 1
        sh = 1.0 if last else 0.5
        if last:
            wood(main, 12, 3)
        for i in range(side * 2):
            t = (i + 0.4 * R.random()) / (side * 2) * 0.93 + 0.03
            x, y, h = at(main, t)
            s = 1 if i & 1 else -1
            L = (l0 + (l1 - l0) * t**0.9) * R.uniform(0.8, 1.12) * (0.72 if t < 0.1 else 1)
            a = h + s * (math.radians(ang) * (1 - 0.42 * t) + R.uniform(-0.13, 0.13))
            p = path(x, y, a, L, s * droop * R.uniform(0.5, 1.2))
            if last:
                wood(p, 4.5, 1.8)
            m = int(L / sub)
            for j in range(m):
                f = 0.08 + 0.90 * (j + 0.6 * R.random()) / m
                px, py, hh = at(p, f)
                e = 1 if j & 1 else -1
                plume(
                    px,
                    py,
                    hh + e * (math.radians(50) * (1 - 0.5 * f) + R.uniform(-0.16, 0.16)),
                    R.uniform(62, 112) * (1.05 - 0.5 * f),
                    sh * R.uniform(0.72, 1.15) * (0.72 + 0.36 * f),
                )
            px, py, hh = at(p, 0.93)
            plume(px, py, hh, R.uniform(60, 90), sh * 1.12)
        px, py, hh = at(main, 0.93)
        plume(px, py, hh, 95, sh * 1.1)
    dn = lambda q: np.asarray(q.resize((S, S), Image.BOX), float)
    a = dn(A) / 255
    c = lin(dn(C))
    c = np.where(a[..., None] > 0.02, c / np.maximum(a, 0.02)[..., None] ** 2.2, c)
    return np.clip(c, 0, 1.5), a, dn(N), dn(T) / 255 / np.maximum(a, 0.02)
