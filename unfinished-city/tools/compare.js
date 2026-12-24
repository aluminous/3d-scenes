'use strict';
const { SCENE, isPort, options, list, open, stop, settle, paint, difference, save, run } = require('./page.js');

const USAGE = `node compare.js BEFORE [AFTER] [options]

Paints the same views with two copies of the scene and says how far apart the
pictures are. AFTER is the scene this folder belongs to, unless you name another.
Either can be the first version or the port: name its web/dist. The port leaves
out its flocks of birds when it is compared with the first version.

  --sheets=0,1,2   which sheets, counted from 0 (all of them)
  --times=0,14     how many seconds into each sheet's camera move (0)
  --night          white pencil on black paper
  --size=WxHxD     page width, height and pixel density (390x720x2, a phone)
  --detail=1.5     from 1, everything, to 2, fewest small things (1.5)
  --save           write both pictures and their difference to shots/`;

const { flags, words: [before, after = SCENE] } = options(USAGE, { sheets: '', times: '0', night: false, size: '390x720x2', detail: '1.5', save: false });
if (!before) { console.log(USAGE); process.exit(2); }

run(async () => {
  let sound = true; const complain = (text) => { sound = false; console.log(text); };
  const pages = await Promise.all([before, after].map(async (scene) => {
    const page = await open({ scene, size: flags.size, touch: parseInt(flags.size, 10) < 600, complain });
    await stop(page, +flags.detail);
    if (isPort(before) !== isPort(after)) await page.evaluate(() => scene.plain());
    return page;
  }));
  const names = await pages[1].evaluate(() => scene.names);
  const sheets = flags.sheets ? list(flags.sheets).map(Number) : names.map((_, i) => i);

  for (const sheet of sheets) for (const time of list(flags.times).map(Number)) {
    const [a, b] = await Promise.all(pages.map(async (page) => {
      await page.evaluate(([sheet, time, night]) => scene.pose(sheet, time, { night }), [sheet, time, !!flags.night]);
      await settle(page);
      return paint(page);
    }));
    const d = difference(a, b), k = (n) => `${Math.round(n / 1000)}k`;
    console.log(`${sheet} ${names[sheet]}, ${time} s:`.padEnd(29)
      + `mean ${d.mean.toFixed(3)}, over 8 levels ${d.faint.toFixed(3)}%, over 32 ${d.clear.toFixed(3)}%, most ${d.most}`.padEnd(66)
      + `| triangles ${k(a.triangles)}, ${k(b.triangles)}, strokes ${k(a.strokes)}, ${k(b.strokes)}`);
    if (a.error || b.error) complain(`WebGL errors: ${a.error} before, ${b.error} after`);
    if (flags.save) for (const [name, picture] of [['before', a], ['after', b], ['difference', d.picture]]) {
      await save(pages[1], `${sheet}_${time}s${flags.night ? '_night' : ''}_${name}`, picture);
    }
  }
  return sound;
});
