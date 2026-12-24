'use strict';
/* ---------------------------------------------------------------------------
   sheets.js : where the draughtsman sets up the board
   Each sheet has a light of its own and a camera that moves with time. Some
   are a slow move from one viewpoint to another; others join the long flight
   down the canyon, which never ends because the city repeats.
--------------------------------------------------------------------------- */
{
  const { V, clamp, lerp, smooth, mod } = UC;
  const C = UC.city, P = C.P, near = (d) => mod(d + P / 2, P) - P / 2;
  const ease = (a, b, x) => { x = clamp((x - a) / (b - a), 0, 1); return x * x * x * (x * (6 * x - 15) + 10); };

  /* metres covered after t seconds, gathering speed from v0 to v1 over T */
  const gone = (t, v0, v1, T) => (t < T ? v0 * t + (v1 - v0) * t * t / (2 * T) : (v0 + v1) * T / 2 + v1 * (t - T));
  const cam = (p, yaw, pitch, fov) => ({ x: p[0], y: p[1], z: p[2], yaw, pitch, fov });
  const mix = (a, b, k, ky = k) => ({ x: lerp(a.x, b.x, k), y: lerp(a.y, b.y, ky), z: lerp(a.z, b.z, k), yaw: lerp(a.yaw, b.yaw, k), pitch: lerp(a.pitch, b.pitch, k), fov: lerp(a.fov, b.fov, k) });
  /* already moving when the sheet opens, and never quite at rest */
  const dolly = (a, b, T) => (t) => mix(a, b, t < T ? 1 - Math.pow(1 - t / T, 1.7) * 0.97 - 0.03 * (1 - t / T) : 1);

  UC.sheets = (city) => {
    const S = city.sights;
    /* the clear way through the canyon: over the banners and through the ring, under one bridge, between the threads of a waterfall, over one train */
    const hump = (z, a, b, c, d) => ease(a, b, mod(z, P)) * (1 - ease(c, d, mod(z, P)));
    const wayX = (z) => C.wayX(z) - 16.5 * hump(z, 2730, 2840, 2870, 2980);
    const wayY = (z) => C.wayY(z) + 50 * hump(z, 1165, 1290, 1420, 1640) - 15 * hump(z, 2250, 2360, 2430, 2540) + 11 * hump(z, 3470, 3560, 3620, 3720);
    /* flying along it, glancing at whatever is worth it */
    const flight = (z) => {
      const p = [wayX(z), wayY(z), z], q = [wayX(z + 170), wayY(z + 170), z + 170]; let d = V.norm([q[0] - p[0], (q[1] - p[1]) * 0.55, 170]);
      for (const s of S) {
        const w = [s.p[0] - p[0], s.p[1] - p[1], near(s.p[2] - z)]; if (w[2] < s.a || w[2] > s.b) continue;
        const k = s.pull * smooth(s.b, s.b * 0.6, w[2]) * smooth(s.a, s.a + 110, w[2]); d = V.norm(V.lerp(d, V.norm(w), k));
      }
      return cam(p, Math.atan2(d[0], d[2]), Math.asin(clamp(d[1], -1, 1)), 1.02);
    };
    /* a viewpoint given by how far along the canyon, how far across, how high */
    const at = (z, s, y, yaw, pitch, fov) => cam([C.gx(z) + s * C.gw(z), y, z], Math.atan2(C.gx(z + 260) - C.gx(z), 260) + yaw, pitch, fov);
    const along = (z0, v0 = 3, v1 = 15, T = 16) => (t) => flight(z0 + gone(t, v0, v1, T));

    /* out along the span, past its end, and on over the city */
    const E = UC.span, span = (t) => {
      t = t < 150 ? t : 190 - 40 * Math.exp((150 - t) / 40); /* and comes to rest before the first tower in the way */
      const m = gone(Math.max(0, t - 12), 0, 10, 30) + t * 0.35, s = 0.8 + m / E.len, k = ease(0.86, 1.7, s), p = E.at(Math.min(s, 1), lerp(30, 15, k), 0), over = Math.max(0, s - 1) * E.len;
      return cam([p[0] + Math.sin(-0.06) * over, 1264 + lerp(0, -4, k) - 30 * ease(1.4, 3.4, s), p[2] + Math.cos(-0.06) * over], lerp(-0.55, -0.02, k), lerp(-0.28, -0.32, k), 1.1);
    };
    /* among the crowd, then up over their heads and through the ring */
    const D = UC.approach, e = D.at(0.022, 0.8, 2.5), gz = 1480, to = Math.atan2(C.gx(gz) - e[0], gz - e[2]), fall = (D.at(0.122, 0.8, 0)[1] - D.at(0.022, 0.8, 0)[1]) / (D.at(0.122, 0.8, 0)[2] - D.at(0.022, 0.8, 0)[2]);
    const gate = (t) => {
      const z = e[2] + gone(t, 0.35, 0.9, 12) + gone(Math.max(0, t - 9), 0, 14, 14), up = ease(8, 25, t), a = cam([lerp(e[0], C.gx(gz) + 8, (z - e[2]) / (gz - e[2])), lerp(e[1] + fall * Math.min(z - e[2], 60), 298, up), z], to, lerp(0.09, -0.07, ease(9, 24, t)), 1.08);
      return z < 1330 ? a : mix(a, flight(z), ease(1330, 1600, z));
    };
    /* into the station with the trains, and out of the other end */
    const rail = city.tracks[0], term = (t) => {
      const z = 1888 + gone(t, 1.6, 9, 14), k = ease(1888, 1952, z), x = lerp(C.gx(z) - 0.45 * C.gw(z), rail.X(z), k), a = cam([x, lerp(232, 226, k), z], Math.atan2(rail.X(z + 90) - rail.X(z), 90) - 0.02 * (1 - k), -0.02, lerp(1, 1.1, k));
      return z < 2172 ? a : mix(a, flight(z), ease(2172, 2290, z));
    };
    /* down beside the falling water, turning to look back up at it */
    const lip = at(3040, 0.1, 532, 3.29, -0.02, 1.2), foot = at(3010, 0.12, 176, 3.34, 0.36, 1.3), down = (t) => mix(lip, foot, 0.12 * Math.min(t / 58, 1) + 0.88 * smooth(6, 64, t));
    /* from over the whole city down to the height of its roofs */
    const high = at(1130, 0, 2120, 0, -0.31, 1), roofs = at(1600, 0, 1400, 0, -0.33, 1), glide = (t) => mix(high, roofs, 0.2 * Math.min(t / 62, 1) + 0.8 * smooth(4, 66, t));
    const st = UC.stairs, F = city.wall(st.z + st.w / 2, st.side, 4), stair = (x, y, z, yaw, pitch, fov) => cam([F.o[0] + x * F.c + z * F.s, y, F.o[2] - x * F.s + z * F.c], F.yaw + Math.PI + yaw, pitch, fov);

    return [
      { name: 'The unfinished span', sun: [-1.2, 0.7], pose: span, stay: 60 },
      { name: 'The gate', sun: [2.4, 0.6], pose: gate, stay: 62, flies: true },
      { name: 'The great stair', sun: [-1, 0.6], pose: dolly(stair(20, 148, 70, -0.1, 0.4, 1.2), stair(6, 232, 34, -0.02, 0.3, 1.2), 60), stay: 44 },
      { name: 'Hanging quarter', sun: [2.6, 0.6], pose: dolly(at(2900, 0.1, 420, 0, 0.25, 1.1), at(2990, 0.02, 452, 0, 0.2, 1.1), 60), stay: 44 },
      { name: 'Low water', sun: [-1, 0.6], pose: dolly(at(3000, 0, 52, 0.1, 0.05, 1.05), at(3064, 0.04, 48, 0.06, 0.08, 1.05), 60), stay: 40 },
      { name: 'Terminus', sun: [1.6, 0.5], pose: term, stay: 60, flies: true },
      { name: 'The falls', sun: [2.6, 0.6], pose: down, stay: 56 },
      { name: 'Rooftops', sun: [-1.5, 0.65], pose: glide, stay: 56 },
      { name: 'The spar', sun: [-2.2, 0.8], pose: along(120), stay: 60, flies: true },
    ];
  };
  UC.ease = ease;
}
