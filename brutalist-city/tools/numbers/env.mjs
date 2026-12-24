// Light and grading for every kind of weather, all day long, and while one kind changes into another. Everything is a
// thousand times as large, so that small differences in small numbers count as well.
import { environment, WEATHER } from '../../js/env.js';

const weather = w => [w.cov, w.over, w.dark, w.direct, w.pale, w.bias, w.fog, w.fogH, w.haze, w.scat, w.mie, w.wet, w.rain, w.snow, w.wind, w.storm];
const light = E => [
  E.night, E.sun, E.moon, E.L, E.lightCol, E.sunE, E.disc, E.sunI, E.tint, E.cov, E.cloudSun, E.cloudAmb, E.over, E.wash, E.pale, E.cool, E.nightCol, E.stars,
  E.ground, E.ambK, E.fogTint, E.scat, E.lamp, E.lit, E.winI, E.shop, E.glow, E.lampIn, E.sh, E.hi, E.sat, E.con, E.bias, E.bloom,
].flat();

export default function* () {
  const kinds = Object.values(WEATHER);
  for (const w of kinds) {
    const all = weather(w);
    for (let i = 0; i < 480; i++) all.push(...light(environment(i / 20, w)));
    yield [w.name, all.map(v => v * 1000)];
  }
  const w = { ...WEATHER.clear }, all = [];
  for (let i = 0; i < 600; i++) {
    const to = kinds[(i / 10 | 0) % 7], part = 1 - Math.exp(-.7 / 5);
    for (const k in to) if (typeof to[k] === 'number') w[k] += (to[k] - w[k]) * part;
    all.push(...weather(w), ...light(environment(i * .37 % 24, w)));
  }
  yield ['changing', all.map(v => v * 1000)];
}
