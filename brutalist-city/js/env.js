// Sun, moon, weather and print grade. Pure CPU arithmetic, one object of uniforms out.
export const WEATHER = {
  clear:    { name: 'Clear',    cov: .4, over: 0,   direct: 1,   fog: .0011, fogH: 20, haze: .00030, scat: 1,   wet: 0,  rain: 0,  snow: 0, wind: .5, mie: 1.1, dark: .15, storm: 0, bias: 1, pale: 0 },
  haze:     { name: 'Haze',     cov: .1,  over: .1,  direct: .86, fog: .0052, fogH: 42, haze: .0010,  scat: 1.25, wet: 0, rain: 0,  snow: 0, wind: .25, mie: 4,  dark: .1,  storm: 0, bias: 1, pale: 0 },
  overcast: { name: 'Overcast', cov: .74, over: .72, direct: .16, fog: .0016, fogH: 40, haze: .00052, scat: .8,  wet: 0, rain: 0, snow: 0, wind: .6, mie: 2,   dark: .08, storm: 0, bias: 1, pale: .75 },
  rain:     { name: 'Rain',     cov: .9,  over: .85, direct: .04, fog: .0034, fogH: 50, haze: .0010,  scat: .8,  wet: 1,  rain: .65, snow: 0, wind: .9, mie: 2, dark: .5,  storm: 0, bias: .94, pale: .3 },
  storm:    { name: 'Storm',    cov: .97, over: .35, direct: .06, fog: .0026, fogH: 60, haze: .0008,  scat: .8,  wet: 1,  rain: 1,  snow: 0, wind: 1.6, mie: 2, dark: .92, storm: 1, bias: .74, pale: 0 },
  fog:      { name: 'Mist',     cov: .12,  over: .34,  direct: .66,  fog: .0135,  fogH: 24, haze: .0022,  scat: 1.25, wet: .2, rain: 0, snow: 0, wind: .15, mie: 4, dark: .1, storm: 0, bias: 1, pale: .6 },
  snow:     { name: 'Snow',     cov: .2, over: .93,  direct: .1,  fog: .0042, fogH: 60, haze: .0014,  scat: .8,  wet: .1, rain: 0,  snow: 1, wind: .45, mie: 2, dark: .06, storm: 0, bias: .98, pale: 1 },
};
const S = (a, b, x) => { const t = Math.min(1, Math.max(0, (x - a) / (b - a))); return t * t * (3 - 2 * t); };
const mix = (a, b, t) => a + (b - a) * t;
const m3 = (a, b, t) => a.map((v, i) => mix(v, b[i], t));
const D = Math.PI / 180;

function celestial(t, dec) {
  // latitude 40; the avenue runs west so the sun goes down in the road
  const H = (t - 12.2) * 15 * D, p = 40 * D, d = dec * D;
  const up = Math.sin(p) * Math.sin(d) + Math.cos(p) * Math.cos(d) * Math.cos(H), so = Math.sin(p) * Math.cos(d) * Math.cos(H) - Math.cos(p) * Math.sin(d), we = Math.cos(d) * Math.sin(H);
  const r = 24 * D; return [so * Math.cos(r) + we * Math.sin(r), up, -so * Math.sin(r) + we * Math.cos(r)];
}
function transmittance(sy, mie) {
  const Rg = 6360, Rt = 6460, p = [0, Rg + .15], s = [Math.sqrt(1 - sy * sy), sy], b = p[1] * s[1], c = p[1] * p[1] - Rt * Rt, L = -b + Math.sqrt(b * b - c), od = [0, 0, 0], N = 40; let t0 = 0;
  for (let i = 0; i < N; i++) { const t1 = L * ((i + 1) / N) ** 2, dt = t1 - t0, t = (t0 + t1) / 2; t0 = t1; const h = Math.max(0, Math.hypot(s[0] * t, p[1] + s[1] * t) - Rg); od[0] += Math.exp(-h / 8) * dt; od[1] += Math.exp(-h / 1.2) * mie * dt; od[2] += Math.max(0, 1 - Math.abs(h - 25) / 15) * dt; }
  return [[5.802e-3, .65e-3], [13.558e-3, 1.881e-3], [33.1e-3, .085e-3]].map(([r, o]) => Math.exp(-(r * od[0] + 4.44e-3 * od[1] + o * od[2])));
}

export function environment(time, w) {
  const sun = celestial(time, 12), moon = celestial((time + 11.2) % 24, -4);
  const el = Math.asin(sun[1]) / D, day = S(-5, 12, el), night = 1 - S(-11, -3, el), gold = S(-5, 1, el) * (1 - S(9, 26, el)), dusk = S(-12, -4, el) * (1 - S(-1.5, 3, el));
  const T = transmittance(Math.max(sun[1], .012), Math.min(w.mie, 2.2)), e = 20 * S(-1.2, 1.6, el);
  // low sun through haze is pushed a little towards the oranges of the reference pictures
  const sunCol = [T[0] * e * mix(1, 1.35, gold), T[1] * e, T[2] * e * mix(1, .8, gold)];
  const moonCol = [.055, .075, .115].map(v => v * night * S(0, .15, moon[1]) * (1 - w.over * .7));
  const useMoon = el < -1.2, dir = useMoon ? moon : sun, lc = (useMoon ? moonCol : sunCol).map(v => v * w.direct);
  const L = [...dir]; const minY = .045; if (L[1] < minY) L[1] = minY; const l = Math.hypot(...L); L.forEach((v, i) => L[i] = v / l);
  const zen = m3(m3([.0035, .0045, .009], [.13, .185, .33], S(-10, -1, el)), [.62, .98, 1.62], S(0, 24, el));
  const glow = [.05, .032, .02].map(v => v * night), sunHigh = transmittance(Math.max(sun[1] + .05, .03), .4).map(v => v * 20 * S(-5, 2, el));
  const amb = zen.map((v, i) => mix(v * .95, (zen[0] + zen[1] + zen[2]) / 3 * [.97, 1, 1.05][i], .35 + .5 * w.over) + glow[i] * (.4 + w.cov));
  // clear evening air keeps the shade cool and lets the lamps be the warm thing; haze keeps its orange
  const cool = Math.max(gold, dusk) * (1 - night * .5) * (1 - S(1.3, 3.4, w.mie) * .8), lumi = c => c[0] * .2126 + c[1] * .7152 + c[2] * .0722, turn = (c, t, k) => m3(c, t.map(v => v * lumi(c)), k);
  const grey = (zen[0] + zen[1] + zen[2]) / 3 * mix(1.5, .85, w.dark), over = [grey * .95 + glow[0] * .8, grey * 1.0 + glow[1] * .8, grey * 1.045 + glow[2] * .8];
  // what the street throws back up
  const ill = Math.max(0, L[1]), ground = [0, 1, 2].map(i => .16 * ((lc[i] * ill * .4) / Math.PI + mix(zen[i], over[i], w.over) * .55) + glow[i] * .25);
  const evening = S(16, 18.4, time) + (1 - S(5, 7.6, time)), late = (1 - S(.5, 2, time)) + S(5, 6.5, time) + S(5, 6, time);
  const lit = Math.min(.8, .13 + .12 * w.over + (time < 12 ? (1 - S(6, 8, time)) * mix(.06, .30, Math.min(1, late)) : S(16, 18.6, time) * mix(.48, .30, S(23, 24, time)))); // by midnight as many are up as just after it
  const shop = Math.max(.22, S(6.4, 7.6, time) * (1 - S(21.6, 23, time)) * .94);
  const lamp = Math.min(1, 1 - S(-2.5, 5, el) + w.dark * .5 * w.over + .6 * S(.007, .013, w.fog));
  const winI = mix(mix(mix(2, .72, gold * S(8, 0, el)), .40, dusk), .17, night) * mix(1, .6, w.over * (1 - night));
  return {
    ambK: m3([1, 1, 1], [.92, 1.01, 1.08], Math.max(gold, dusk) * (1 - night * .6)).map(v => v * 1.52 * mix(1, .70, Math.max(gold, dusk)) * mix(1, .8, night) * mix(1, .56, cool)),
    wash: mix(.36 + .34 * S(2.4, 4, w.mie) * (1 - w.over), .12, gold) * (1 - night) * (1 - dusk * .6),
    sun, moon, el, night, day, gold, dusk, L, lightCol: lc, sunE: sunCol, sunI: 20, evening,
    pale: w.pale, cool, cov: w.cov * mix(1, .5, cool * (1 - w.over)), cloudSun: turn(sunHigh, [1.16, .99, .66], cool * .8).map((v, i) => v * [1, .97, .95][i] * mix(1, .35, w.over) + moonCol[i] * 5), cloudAmb: turn(amb, [.84, 1.02, 1.2], cool * .8), over, ground: turn(ground, [1.05, 1, .92], cool * .6),
    tint: m3([1, 1, 1], [1.06, 1, .93], gold * .8), nightCol: [.0075 + glow[0] * .16, .0105 + glow[1] * .14, .021 + glow[2] * .1].map(v => v * mix(.15, 1, night) * S(2, -8, el)),
    stars: night * (1 - w.over) * .5, disc: (1 - w.over) * S(-1.2, 0, el), lit, lamp, winI, shop, lampIn: [1, .68, .40].map(v => v * mix(winI * (1 + .6 * night), .62, dusk) * 1.05), glow: mix(mix(1.7, 1.2, Math.max(gold, dusk)), .42, night),
    fogTint: m3([1, 1, 1], [1.05, .97, .95], gold).map(v => v * (1 + .7 * S(.005, .012, w.fog) * (1 - night) + .3 * w.snow * (1 - night))), scat: w.scat * mix(1, 1.15, gold),
    sh: m3(m3(m3([.97, 1, 1.02], [.92, .99, 1.07], gold), [.86, .99, 1.11], dusk), [.9, .97, 1.1], night), hi: m3(m3([1.03, 1, .965], [1.06, 1, .92], gold), [1.03, 1, .95], Math.max(night, dusk)),
    sat: mix(mix(1.05, 1.12, gold), 1.05, night) - w.over * .04, con: .15 + .10 * gold, bias: w.bias * mix(mix(1.06 + .2 * w.over, 1.08, gold), 1.02 + .3 * w.over, night) * mix(1, .95 + .2 * w.over, dusk), bloom: mix(.045, .085, Math.max(night, gold * .8, w.over * .5)),
  };
}
export { S, mix };
