'use strict';
/* ---------------------------------------------------------------------------
   traffic.js : everything that moves
   Trains keep to the rail lines, skiffs thread the canyon, airships cross
   above it, birds turn on the updraughts and vents let off steam.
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

  UC.traffic = (E, city) => {
    const { P, tracks, gx, gw, wayY } = city, r = rng(99), NEAR = 3000;
    const M = { nose: E.model(coach(true), 90), mid: E.model(coach(false), 260), skiff: E.model(skiff(), 90), freight: E.model(freighter(), 40), ship: E.model(airship(), 12) };

    /* arc length along each line, so coaches stay coupled on the bends */
    const lines = tracks.map((t) => { const s = [0]; for (let i = 1; i < t.path.length; i++) s.push(s[i - 1] + V.dist(t.path[i], t.path[i - 1])); return { t, s, len: s[s.length - 1] }; });
    const along = (l, d, off) => { d = mod(d, l.len); let a = 0, b = l.s.length - 1; while (b - a > 1) { const m = (a + b) >> 1; if (l.s[m] <= d) a = m; else b = m; } const u = (d - l.s[a]) / (l.s[b] - l.s[a]), p = V.lerp(l.t.path[a], l.t.path[b], u), q = V.sub(l.t.path[b], l.t.path[a]), h = Math.hypot(q[0], q[2]); return [p[0] + q[2] / h * off, p[1], p[2] - q[0] / h * off]; };
    const trains = []; lines.forEach((l, i) => { for (const dir of l.t.gauge ? [1, -1] : [1]) { const n = l.t.gauge ? 4 : 3; for (let k = 0; k < n; k++) { const t = { l, dir, s: (k + r() * 0.5) / n * l.len, v: r.range(24, 36), cars: r.int(6, 9) }; if (k) t.v = trains[trains.length - 1].v; trains.push(t); } } });

    /* light craft weave through the canyon; heavier ones hold their height */
    const craft = []; for (let i = 0; i < 64; i++) craft.push({ kind: r() < 0.86 ? 'skiff' : 'freight', z: r() * P, side: r.range(-0.6, 0.6), h: r() < 0.7 ? r.range(70, 260) : r.range(-130, -70), dir: r.sign(), v: r.range(30, 70), ph: r() * 9 });
    const lanes = []; for (let i = 0; i < 40; i++) lanes.push({ x: r() * P, z: r() * P, y: r.range(620, 1120), a: Math.round(r() * 4) * Math.PI / 2 + r.range(-0.12, 0.12), v: r.range(26, 60), kind: r() < 0.62 ? 'skiff' : 'freight', s: r.range(1.2, 2) });
    const ships = [[0.32, 0.5, 610, 0.2], [0.62, 0.2, 760, 2.9], [0.45, 0.8, 890, 0.5], [0.9, 0.55, 1020, 4.0]].map(([x, z, y, a]) => ({ x: x * P, z: z * P, y, a, v: 7 }));

    const flocks = []; for (let i = 0; i < 9; i++) { const z = (i + r() * 0.6) / 9 * P; flocks.push({ z, x: gx(z) + r.range(-0.5, 0.5) * gw(z), y: wayY(z) + r.range(-20, 110), R: r.range(26, 60), birds: Array.from({ length: r.int(12, 26) }, () => [r() * 1.6, r.range(-9, 9), r.range(-9, 9), r() * 6, r.range(7, 10)]), w: r.range(0.1, 0.18) * r.sign(), ph: r() * 9 }); }
    E.birds(9 * 26 * 2);

    const near = (d) => mod(d + P / 2, P) - P / 2;
    const put = (m, x, y, z, dx, dy, dz, s = 1) => { if (m.count >= m.max) return; const h = Math.hypot(dx, dz) || 1, l = Math.hypot(h, dy) || 1, o = m.count++ * 8; m.data.set([x, y, z, s, dz / h, dx / h, -dy / l, h / l], o); };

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
      for (const t of trains) {
        const lead = t.s + t.dir * t.v * time, off = t.l.t.gauge * t.dir;
        for (let i = 0; i < t.cars; i++) {
          const s = lead - t.dir * i * 27, p = along(t.l, s, off), x = nx(p[0] - cam.x), z = nz(p[2] - cam.z); if (x * x + z * z > NEAR * NEAR) continue;
          const a = along(t.l, s - 8, off), b = along(t.l, s + 8, off), k = i === t.cars - 1 ? -t.dir : t.dir, d = [near(b[0] - a[0]) * k, (b[1] - a[1]) * k, near(b[2] - a[2]) * k];
          put(i === 0 || i === t.cars - 1 ? M.nose : M.mid, x, p[1] - cam.y + 0.1, z, ...d);
        }
      }
      for (const c of craft) {
        const at = (q) => { const z = c.z + c.dir * c.v * q; return [gx(z) + (c.side + 0.12 * Math.sin(q * 0.21 + c.ph)) * gw(z), wayY(z) + c.h + 9 * Math.sin(q * 0.33 + c.ph * 2), z]; };
        const p = at(time), q = at(time + 0.4), x = near(p[0] - cam.x), z = near(p[2] - cam.z); if (x * x + z * z < 1800 * 1800) put(M[c.kind], x, p[1] - cam.y, z, q[0] - p[0], q[1] - p[1], q[2] - p[2]);
      }
      for (const c of lanes) { const x = nx(c.x + Math.sin(c.a) * c.v * time - cam.x), z = nz(c.z + Math.cos(c.a) * c.v * time - cam.z); put(M[c.kind], x, c.y - cam.y, z, Math.sin(c.a), 0, Math.cos(c.a), c.s); }
      for (const c of ships) { const x = nx(c.x + Math.sin(c.a) * c.v * time - cam.x), z = nz(c.z + Math.cos(c.a) * c.v * time - cam.z); put(M.ship, x, c.y + 6 * Math.sin(time * 0.05 + c.a) - cam.y, z, Math.sin(c.a), 0, Math.cos(c.a)); }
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
