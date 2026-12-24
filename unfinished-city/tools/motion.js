'use strict';
const { SCENE, options, list, open, stop, paint, difference, save, run } = require('./page.js');

const MOVES = ['cruise', 'look', 'whip', 'zoom', 'fly', 'dash'];
/* percent of the page that may differ, in the worst frame and on average. A stray pixel shows
   through a gap now and then; a wrong guess shows in frame after frame. */
const WORST = 0.02, MEAN = 0.003;
const USAGE = `node motion.js [options]

The engine leaves out whatever stands behind something else, going by what it
saw a frame or two ago. If it guesses wrong while the camera moves, buildings
pop. This paints the same moving shot twice, once like that and once with
everything drawn, and fails if the two differ by more than a stray pixel.

  --sheets=1,5     which sheets, counted from 0 (1,5)
  --moves=...      any of ${MOVES.join(', ')} (cruise,dash)
                   cruise is the sheet's own camera; look and whip turn the
                   head; fly and dash leave the sheet for free flight
  --frames=16      how many frames to paint; hiding sets in after about four (16)
  --step=0.0667    seconds from one frame to the next; longer is harder (1/15)
  --late=2         frames the engine's answer is held back, as on a slow phone (2)
  --size=WxHxD     page width, height and pixel density (390x720x1)
  --scene=DIR      another copy of the scene
  --save           write the worst frame of each shot to shots/`;

const { flags } = options(USAGE, { sheets: '1,5', moves: 'cruise,dash', frames: '16', step: 1 / 15, late: '2', size: '390x720x1', scene: SCENE, save: false });
if (list(flags.moves).some((m) => !MOVES.includes(m))) { console.log(USAGE); process.exit(2); }

/* --- these three run in the page --- */
function prepare([everything, late]) {
  const { E } = UC.app, veiled = E.veiled.bind(E); let waited = 0;
  E.seeAll = everything; E.probe = () => 200; /* free flight at one speed, whatever lies ahead */
  E.veiled = function (eye) {
    if (this.asked && waited < late) { waited++; return this.veil && !this.seeAll ? this.veil.from(eye) : null; }
    waited = 0; return veiled(eye);
  };
}
function begin([sheet, move]) {
  const { S, sheets } = UC.app; S.keys.clear(); pose(sheet, 0, { hold: false });
  if (move === 'fly' || move === 'dash') Object.assign(S, { me: { ...sheets[sheet].pose(0) }, free: true, fly: true, vel: [0, 0, 0] });
  if (move === 'dash') S.keys.add('ShiftLeft');
}
function advance([move, step]) {
  const { S } = UC.app; S.idle = 0;
  if (move === 'look') S.look.ty = S.look.yaw += 0.05;
  if (move === 'whip') S.look.ty = S.look.yaw += 0.16;
  if (move === 'zoom') S.zoom = S.tz = Math.max(0.15, S.zoom * 0.9);
  UC.app.step(step);
}

run(async () => {
  let sound = true; const complain = (text) => { sound = false; console.log(text); };
  const pages = await Promise.all([true, false].map(async (everything) => {
    const page = await open({ scene: flags.scene, size: flags.size, touch: parseInt(flags.size, 10) < 600, complain });
    await stop(page); await page.evaluate(prepare, [everything, +flags.late]);
    return page;
  }));

  for (const sheet of list(flags.sheets).map(Number)) for (const move of list(flags.moves)) {
    const off = [], n = [0, 0]; let worst = -1, shots;
    await Promise.all(pages.map((page) => page.evaluate(begin, [sheet, move])));
    for (let i = 0; i < +flags.frames; i++) {
      const [all, some] = await Promise.all(pages.map(async (page) => {
        if (i) await page.evaluate(advance, [move, +flags.step]);
        const picture = await paint(page); await page.evaluate(() => answered());
        return picture;
      }));
      const d = difference(all, some); off.push(d.faint); n[0] += all.triangles; n[1] += some.triangles;
      if (d.faint > worst) { worst = d.faint; shots = { everything: all, hiding: some, difference: d.picture }; }
    }
    const mean = off.reduce((a, b) => a + b, 0) / off.length, ok = worst <= WORST && mean <= MEAN, k = (n) => `${Math.round(n / flags.frames / 1000)}k`;
    sound &&= ok;
    console.log(`${ok ? 'ok  ' : 'FAIL'} sheet ${sheet} ${move.padEnd(6)} off by ${mean.toFixed(4)}%, at worst ${worst.toFixed(3)}%`
      + ` | triangles ${k(n[0])}, ${k(n[1])} with hiding | ${off.map((p) => (p ? p.toFixed(3) : '0')).join(' ')}`);
    if (flags.save) for (const name in shots) await save(pages[0], `${sheet}_${move}_${name}`, shots[name]);
  }
  return sound;
});
