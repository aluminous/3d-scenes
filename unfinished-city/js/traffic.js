'use strict';
/* ---------------------------------------------------------------------------
   traffic.js : everything that moves
   Trains keep to their rails, skiffs, freighters and airships to their
   lanes, birds turn on the updraughts and vents let off steam.
--------------------------------------------------------------------------- */
{
  const { Builder, T, L, V, lerp, mod, rng, TAU, clamp } = UC;

  const solo = (seed, f) => { const B = new Builder(1e9, 1, seed); B.at(0, 0); f(B, B.frame(0, 0, 0, 0)); return B.finish()[0]; };

  /* a coach, 27 m long, nose optional. Section runs sill -> side -> roof */
  const coach = (nose) => solo(nose ? 5 : 6, (B, F) => {
    const half = [[2.1, 0.5], [2.75, 0.95], [2.88, 2.2], [2.82, 3.6], [2.45, 4.75], [1.55, 5.4], [0, 5.65]], Z = [];
    const len = 27, a = -len / 2 + 0.35, b = len / 2 - (nose ? 0 : 0.35);
    if (nose) { Z.push(a, a + 8, a + 15); for (let i = 1; i <= 9; i++) Z.push(a + 15 + (b - a - 15) * i / 9); } else Z.push(a, 0, b);
    for (const s of [-1, 1]) {
      const P = []; for (const z of Z) { const t = nose ? clamp((z - (a + 15)) / (b - a - 15), 0, 1) : 0, sx = 1 - 0.66 * Math.pow(t, 2.3), sy = 1 - 0.52 * Math.pow(t, 2), lift = 0.7 * Math.pow(t, 3); for (const p of half) P.push([s * p[0] * sx, 0.5 + lift + (p[1] - 0.5) * sy, z]); }
      B.grid(P, Z.length, half.length, { type: T.TRAIN, tone: 112, edge: true, smoothK: true, size: 30, u0: 0, lineK: (k) => (k === 0 ? [0.85, 30] : k === 5 ? [0.4, 5] : 0), lineI: (i) => (i === 0 || (!nose && i === Z.length - 1) ? [0.8, 14] : 0) });
      const E = nose ? [0] : [0, Z.length - 1]; /* bulkheads */
      B.open({ type: T.DARK, tone: 170 }, 8); for (const e of E) { const c = B.vx([0, 0.5, Z[e]], 0, 0, [0, 0, 1]), q = half.map((p) => B.vx([s * p[0], p[1], Z[e]], p[0], p[1], [0, 0, 1])); for (let i = 0; i < q.length - 1; i++) B.tri(c, q[i], q[i + 1]); } B.shut();
      if (nose) { B.open({ type: T.PLAIN, tone: 130 }, 6); const o = (Z.length - 1) * half.length, c = B.vx([0, 1.4, b], 0, 0, [0, 0, 1]), q = half.map((_, i) => B.vx(P[o + i], 0, 0, [0, 0, 1])); for (let i = 0; i < q.length - 1; i++) B.tri(c, q[i], q[i + 1]); B.shut(); }
    }
    B.box(F, -1.9, 1.9, 0, 0.9, a + 1, a + 11, { type: T.DARK, lw: 0 }); if (!nose) B.box(F, -1.9, 1.9, 0, 0.9, 2, b - 1, { type: T.DARK, lw: 0 });
    for (const [z, w, l] of [[-9.5, 2.2, 4], [-3.4, 1.7, 3], [1.6, 2.2, 2.4]]) B.box(F, -w / 2, w / 2, 5.4, 6.05, z - l / 2, z + l / 2, { type: T.LOUVRE, tone: 120, lw: 0.5 });
    B.line([0, 5.67, a], [0, 5.67, a + 13], 0.3, 3, L.POLY);
  });

  const skiff = () => solo(8, (B, F) => {
    const n = 11, P = [], m = 10; for (let i = 0; i <= n; i++) { const t = i / n, z = -8 + 17 * t, w = 3.1 * Math.pow(Math.sin(Math.PI * Math.min(1, 0.16 + t * 0.84)), 0.7) + 0.05, h = 1.5 * Math.pow(Math.sin(Math.PI * Math.min(1, 0.12 + t * 0.88)), 0.8) + 0.05; for (let k = 0; k <= m; k++) { const a = k / m * TAU; P.push([Math.cos(a) * w, Math.sin(a) * h * (Math.sin(a) > 0 ? 1.15 : 0.7), z]); } }
    B.grid(P, n + 1, m + 1, { type: T.HULL, tone: 118, edge: true, closedK: true, smoothK: true, size: 16 });
    B.lathe({ ...F, o: [0, 1.05, 1.6] }, [[1.5, 0], [1.25, 0.7], [0, 1]], 0, TAU, 10, { type: T.DARK, lw: 0.5 });
    for (const s of [-1, 1]) { B.extr({ ...F, o: [s * 4.4, 0, -3] }, [[-3, -0.15], [2.4, -0.15], [0.6, 0.2], [-3, 0.25]], -2, 2, { type: T.PLAIN, tone: 126, lw: 0.75 }); B.pipe([[s * 6, -0.2, -5.2], [s * 6, -0.2, -0.6]], 0.8, { sides: 8, tone: 150, size: 5 }); }
    B.extr({ ...F, o: [0, 1, -5.4] }, [[-2.8, 0], [1.6, 0], [-1.8, 2.8], [-3, 2.8]], -0.14, 0.14, { type: T.PLAIN, lw: 0.75 });
  });

  const freighter = () => solo(9, (B, F) => {
    B.box(F, -2.4, 2.4, 0, 3.2, -34, 26, { type: T.PANELS, tone: 134, lw: 0.75 }); B.extr(F, [[26, -3], [37, -1.6], [39, 1.4], [33, 6.5], [26, 7]], -6, 6, { type: T.PANELS, lw: 0.85, tone: 118 }); B.box(F, -5, 5, 2.6, 4.2, 33.6, 37, { type: T.DARK, lw: 0.4 });
    for (let i = 0; i < 5; i++) for (const s of [-1, 1]) B.box(F, s > 0 ? 2.7 : -9.4, s > 0 ? 9.4 : -2.7, -5.4 + (i % 2) * 0.6, 3, -33 + i * 11.6, -23.4 + i * 11.6, { type: i % 3 ? T.RIBS : T.PANELS, tone: 114 + ((i * 37 + s * 11) % 40), lw: 0.7 });
    for (const s of [-1, 1]) for (const z of [-37, 18]) { B.pipe([[s * 12.5, 1, z - 5], [s * 12.5, 1, z + 5]], 2.6, { sides: 12, tone: 142, size: 12, rings: 1 }); B.beam([s * 9, 1.4, z], [s * 12, 1.2, z], 1.6, 1, { lw: 0.5 }); }
  });

  const airship = () => solo(10, (B, F) => {
    const n = 26, m = 20, P = [], len = 210; for (let i = 0; i <= n; i++) { const t = i / n, z = (t - 0.5) * len, q = 25 * Math.pow(Math.max(0, 1 - Math.pow(Math.abs(t - 0.56) / (t < 0.56 ? 0.565 : 0.445), 2.4)), 0.62) + 0.02; for (let k = 0; k <= m; k++) { const a = k / m * TAU + Math.PI / 2; P.push([Math.cos(a) * q, Math.sin(a) * q * 0.94, z]); } }
    B.grid(P, n + 1, m + 1, { type: T.HULL, tone: 116, edge: true, closedK: true, smoothK: true, size: 200, swap: false, lineI: (i) => (i % 2 ? 0 : [0.55, 34]), lineK: (k) => (k % 2 ? 0 : [0.45, 26]) });
    B.extr(F, [[-6, -30], [34, -30], [42, -25.5], [38, -21.5], [-12, -21.5]], -4.6, 4.6, { type: T.WINDOWS, tone: 122, lw: 0.8 });
    for (const [x, y, w, h] of [[0, 20, 1.4, 20], [0, -34, 1.4, 16]]) B.extr({ ...F, o: [0, y, -84] }, h > 17 ? [[-24, -8], [14, -4], [-8, h - 2], [-26, h]] : [[-24, 22], [14, 18], [-8, 2], [-26, 0]], -w / 2, w / 2, { type: T.RIBS, lw: 0.8 });
    for (const s of [-1, 1]) { B.prism({ ...F, o: [s * 24, 0, -84] }, [[-s * 10, -22], [-s * 10, 16], [s * 14, -6], [s * 15, -25]], -0.7, 0.7, { type: T.RIBS, lw: 0.8 }); B.pipe([[s * 21, -19, 20], [s * 21, -19, 34]], 2.6, { sides: 10, tone: 150, size: 12 }); B.beam([s * 14, -17, 27], [s * 20, -19, 27], 1.4, 0.8, { lw: 0.5 }); }
  });

  /* lanes through the air. Each is a smooth curve past points to steer by, which lie evenly spread once around the tile: how far across,
     and how high. They clear every wall, every train and each other, and keep away from the reader */
  const SKIFFS = [
    [[2056, 528], [2084, 536], [2096, 525], [2093, 503], [2078, 480], [2052, 467], [2017, 473], [1976, 494], [1934, 517], [1897, 527], [1870, 512], [1856, 481], [1859, 460], [1891, 462], [1945, 481], [2006, 506]],
    [[2296, 505], [2278, 526], [2237, 516], [2188, 488], [2146, 457], [2126, 437], [2132, 433], [2135, 442], [2107, 456], [2025, 465], [1926, 461], [1877, 442], [1930, 417], [2068, 408], [2204, 426], [2276, 464]],
    [[2191, 441], [2221, 438], [2220, 419], [2197, 393], [2159, 370], [2113, 359], [2061, 360], [2006, 362], [1950, 378], [1896, 405], [1860, 416], [1859, 402], [1856, 389], [1903, 391], [2010, 389], [2120, 419]],
    [[2121, 572], [2155, 581], [2172, 579], [2172, 570], [2155, 556], [2123, 540], [2080, 524], [2029, 510], [1976, 498], [1928, 488], [1895, 480], [1887, 478], [1914, 485], [1961, 502], [2017, 526], [2073, 552]],
    [[2105, 247], [2101, 265], [2082, 270], [2058, 265], [2040, 259], [2037, 257], [2041, 257], [2039, 259], [2020, 262], [1972, 264], [1916, 256], [1887, 240], [1908, 223], [1966, 210], [2034, 208], [2085, 223]],
    [[2196, 258], [2215, 299], [2209, 327], [2182, 324], [2148, 305], [2120, 287], [2096, 276], [2068, 271], [2029, 273], [1973, 274], [1916, 268], [1886, 258], [1908, 247], [1972, 234], [2062, 219], [2146, 225]],
    [[2084, 277], [2120, 274], [2130, 262], [2120, 242], [2098, 220], [2074, 203], [2056, 197], [2036, 206], [1980, 236], [1892, 272], [1836, 284], [1823, 281], [1851, 275], [1902, 272], [1965, 272], [2029, 275]],
    [[2146, 574], [2182, 586], [2195, 577], [2191, 560], [2176, 548], [2143, 546], [2083, 550], [2009, 555], [1936, 558], [1879, 554], [1855, 538], [1882, 506], [1959, 484], [2006, 478], [2032, 496], [2087, 537]],
    [[2206, 447], [2213, 455], [2198, 443], [2179, 415], [2173, 375], [2171, 353], [2158, 359], [2130, 365], [2083, 367], [2013, 374], [1935, 388], [1886, 402], [1896, 409], [1962, 403], [2068, 391], [2159, 416]],
  ];
  const FREIGHTERS = [
    [[2060, 511], [2107, 527], [2134, 521], [2141, 500], [2130, 472], [2103, 446], [2062, 430], [2011, 426], [1957, 428], [1910, 431], [1880, 428], [1867, 417], [1860, 410], [1879, 420], [1931, 446], [1997, 480]],
    [[2296, 274], [2278, 268], [2238, 253], [2189, 232], [2144, 212], [2108, 202], [2081, 206], [2051, 222], [1997, 249], [1928, 272], [1875, 279], [1872, 275], [1944, 267], [2085, 262], [2211, 265], [2278, 271]],
    [[2096, 654], [2132, 650], [2149, 643], [2142, 634], [2115, 625], [2075, 619], [2027, 617], [1976, 620], [1928, 626], [1889, 634], [1866, 643], [1867, 651], [1894, 657], [1938, 659], [1992, 658], [2047, 656]],
  ];
  /* above the roofs; the second lot leads across the canyon, their points are so far along the tile */
  const ALONG = [
    [[2355, 1140], [2150, 1125], [2183, 1124], [2358, 1121]],
    [[305, 689], [279, 705], [289, 733], [153, 714]],
    [[774, 770], [624, 784], [788, 785], [804, 768]],
    [[1258, 859], [1272, 844], [1166, 870], [1176, 857]],
    [[3722, 928], [3811, 947], [3797, 911], [3738, 920]],
    [[3299, 1092], [3426, 1124], [3287, 1115], [3435, 1131]],
  ];
  const ACROSS = [
    [[3939, 771], [3741, 844], [3730, 727], [3930, 791]],
    [[1490, 868], [1445, 920], [1432, 1011], [1510, 873]],
    [[2387, 935], [2398, 953], [2508, 1038], [2489, 985]],
    [[2907, 1129], [2874, 994], [2909, 1111], [2748, 988]],
  ];
  /* where each airship is at first, as a part of its round, and its lane */
  const AIRSHIPS = [
    [0.5, [[694, 608], [662, 616], [644, 627], [646, 640], [676, 654], [746, 667], [869, 678], [1047, 686], [1154, 689], [1157, 680], [1102, 660], [1006, 638], [914, 619], [844, 608], [786, 603], [736, 603]]],
    [0.2, [[2592, 834], [2569, 822], [2551, 805], [2550, 791], [2574, 784], [2608, 783], [2630, 785], [2620, 789], [2599, 795], [2627, 802], [2640, 810], [2635, 818], [2633, 826], [2631, 833], [2625, 837], [2612, 838]]],
    [0.8, [[2181, 894], [2254, 896], [2301, 898], [2319, 899], [2305, 899], [2263, 898], [2197, 896], [2114, 894], [2022, 892], [1933, 891], [1859, 890], [1822, 890], [1835, 890], [1895, 890], [1986, 891], [2088, 892]]],
    [0.55, [[1428, 1026], [1679, 1037], [1937, 1048], [2203, 1058], [2480, 1066], [2769, 1070], [3067, 1068], [3368, 1057], [3657, 1042], [3909, 1028], [44, 1017], [268, 1009], [491, 1005], [717, 1005], [947, 1009], [1184, 1016]]],
  ];
  /* rounds before the great falls, for those who come to see them: the middle, and how wide */
  const ROUNDS = [[[1725, 535, 2922], [55, 42]], [[1728, 392, 2922], [50, 38]]];

  UC.traffic = (E, city) => {
    const { P, tracks, gx, gw, wayY } = city, NEAR = 3000, near = (d) => mod(d + P / 2, P) - P / 2;
    const M = { nose: E.model(coach(true), 90), mid: E.model(coach(false), 260), skiff: E.model(skiff(), 90), freight: E.model(freighter(), 40), ship: E.model(airship(), 12) };

    /* arc length along each line, so coaches stay coupled on the bends */
    const lines = [], riders = []; let r = rng(99);
    const line = (path) => { const s = [0]; for (let i = 1; i < path.length; i++) s.push(s[i - 1] + V.dist(path[i], path[i - 1])); const l = { path, s, len: s[s.length - 1] }; lines.push(l); return l; };
    const along = (l, d, off) => { d = mod(d, l.len); let a = 0, b = l.s.length - 1; while (b - a > 1) { const m = (a + b) >> 1; if (l.s[m] <= d) a = m; else b = m; } const u = (d - l.s[a]) / (l.s[b] - l.s[a]), p = V.lerp(l.path[a], l.path[b], u), q = V.sub(l.path[b], l.path[a]), h = Math.hypot(q[0], q[2]); return [p[0] + q[2] / h * off, p[1], p[2] - q[0] / h * off]; };
    for (const t of tracks) {
      const l = line(t.path.map((p) => [p[0], p[1] + 0.1, p[2]]));
      for (const dir of t.gauge ? [1, -1] : [1]) {
        const n = t.gauge ? 4 : 3; let pace = 0; /* the same for all of them, or they would run into each other */
        for (let k = 0; k < n; k++) {
          const s = (k + r() * 0.5) / n * l.len, v = r.range(24, 36), cars = r.int(6, 9); pace = pace || v;
          for (let i = 0; i < cars; i++) { const end = i === cars - 1; riders.push({ m: i && !end ? M.mid : M.nose, l, off: t.gauge * dir, s: s - dir * i * 27, v: pace * dir, front: end ? -dir : dir, k: 1, near: true }); } /* both ends of a train have a nose */
        }
      }
    }

    /* the curve of a lane, once around. Where it goes on into the next tile, so do its points: each is taken where it is nearest */
    const curve = (pts, across) => {
      const n = pts.length, path = []; let side = pts[0][0];
      for (let i = 0; i <= 256; i++) {
        const k = Math.floor(i * n / 256), t = i * n % 256 / 256, u = 1 - t, w = [u * u * u, t * t * (3 * t - 6) + 4, u * u * (3 * u - 6) + 4, t * t * t];
        let x = 0, y = 0; for (let j = 0; j < 4; j++) { const p = pts[(k + j + n - 1) % n]; x += w[j] / 6 * near(p[0] - side); y += w[j] / 6 * p[1]; }
        side += x; path.push(across ? [i / 256 * P, y, side] : [side, y, i / 256 * P]);
      }
      return path;
    };
    const circle = ([x, y, z], [a, b]) => Array.from({ length: 65 }, (_, i) => { const t = i / 64 * TAU, s = Math.sin(t); return [x + a * Math.cos(t), y + 8 * s, z + b * s]; });
    const fly = (path, v, from, craft) => { const l = line(path); for (const f of from) { const [m, k] = craft(); riders.push({ m, l, off: 0, s: f * l.len, v, front: Math.sign(v), k }); } };
    const spread = (n) => Array.from({ length: n }, (_, k) => (k + r() * 0.5) / n), way = (i) => (i % 2 ? -1 : 1); /* every other lane goes the other way */
    r = rng(5);
    SKIFFS.forEach((p, i) => fly(curve(p), way(i) * r.range(30, 70), spread(6), () => [M.skiff, 1]));
    FREIGHTERS.forEach((p, i) => fly(curve(p), way(i) * r.range(30, 50), spread(3), () => [M.freight, 1]));
    [...ALONG, ...ACROSS].forEach((p, i) => fly(curve(p, i >= ALONG.length), way(i) * r.range(26, 60), spread(4), () => [r() < 0.62 ? M.skiff : M.freight, r.range(1.2, 2)]));
    AIRSHIPS.forEach(([from, p], i) => fly(curve(p), way(i) * 7, [from], () => [M.ship, 1]));
    ROUNDS.forEach(([middle, wide], i) => fly(circle(middle, wide), way(i) * r.range(12, 16), spread(2), () => [M.skiff, 1]));

    /* a kind has only so many places: tell whoever adds more */
    for (const k in M) if (riders.filter((c) => c.m === M[k]).length > M[k].max) throw new Error(`Too many of one kind: ${k}`);

    /* the state that seed 99 had come to when lanes were still drawn from it: the flocks are to stay where they always were */
    r = rng(469402672);
    const flocks = []; for (let i = 0; i < 9; i++) { const z = (i + r() * 0.6) / 9 * P; flocks.push({ z, x: gx(z) + r.range(-0.5, 0.5) * gw(z), y: wayY(z) + r.range(-20, 110), R: r.range(26, 60), birds: Array.from({ length: r.int(12, 26) }, () => [r() * 1.6, r.range(-9, 9), r.range(-9, 9), r() * 6, r.range(7, 10)]), w: r.range(0.1, 0.18) * r.sign(), ph: r() * 9 }); }
    E.birds(9 * 26 * 2);

    const put = (m, x, y, z, dx, dy, dz, s = 1) => { const h = Math.hypot(dx, dz) || 1, l = Math.hypot(h, dy) || 1, o = m.count++ * 8; m.data.set([x, y, z, s, dz / h, dx / h, -dy / l, h / l], o); };

    /* nearest vents, each a few puffs climbing and thinning */
    const vents = (time, cam) => {
      const a = []; for (const s of city.steam) { const x = near(s.p[0] - cam.x), z = near(s.p[2] - cam.z), y = s.p[1] - cam.y, d = Math.hypot(x, y, z); if (d < 1500) a.push([d / (s.r + 6), s, x, y, z]); }
      a.sort((p, q) => p[0] - q[0]); let n = 0; E.puffA.fill(0);
      const add = (x, y, z, q, w) => { if (n < 24) { E.puff.set([x, y, z, q], n * 4); E.puffA[n++] = w; } };
      for (const [, s, x, y, z] of a) { if (s.still) { add(x, y, z, s.r, s.a); continue; } for (let i = 0; i < 4; i++) { const t = (time * 0.055 + s.ph + i / 4) % 1; add(x + t * t * 22, y + t * s.r * 6.5, z + t * 9, s.r * (0.45 + 1.7 * t), s.a * Math.sin(Math.PI * Math.min(1, t * 1.25 + 0.06)) * (1 - t * 0.5)); } if (n >= 24) break; }
    };

    return (time, cam) => {
      /* the one copy that is drawn is the one around a point ahead: a thing changes sides far away or behind the reader */
      const q = 1500 * Math.cos(cam.pitch), ax = Math.sin(cam.yaw) * q, az = Math.cos(cam.yaw) * q, nx = (d) => near(d - ax) + ax, nz = (d) => near(d - az) + az;
      vents(time, cam);
      for (const k in M) M[k].count = 0;
      for (const c of riders) {
        const q = c.s + c.v * time, p = along(c.l, q, c.off), x = nx(p[0] - cam.x), z = nz(p[2] - cam.z); if (c.near && x * x + z * z > NEAR * NEAR) continue;
        const a = along(c.l, q - 8, c.off), b = along(c.l, q + 8, c.off);
        put(c.m, x, p[1] - cam.y, z, near(b[0] - a[0]) * c.front, (b[1] - a[1]) * c.front, near(b[2] - a[2]) * c.front, c.k);
      }
      let n = 0; const o = E.bird;
      for (const f of flocks) {
        const bx = near(f.x - cam.x), bz = near(f.z - cam.z); if (bx * bx + bz * bz > 1100 * 1100) continue;
        for (const b of f.birds) {
          const a = f.ph + time * f.w + b[0], c = Math.cos(a), s = Math.sin(a), x = bx + c * (f.R + b[1]), y = f.y - cam.y + b[2] + 5 * Math.sin(time * 0.2 + b[3]), z = bz + s * (f.R + b[1]), g = Math.sign(f.w);
          const flap = Math.sin(time * b[4] + b[3]) * (Math.sin(time * 0.6 + b[3]) > -0.3 ? 0.62 : 0.12) + 0.12, k = 1.15; /* wings reach across the line of flight */
          for (const e of [-1, 1]) o.line(n++, x, y, z, x + e * c * k - s * g * 0.25, y + flap * k, z + e * s * k + c * g * 0.25);
        }
      }
      o.n = n;
    };
  };
}
