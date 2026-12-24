// Takes pictures of the original, to compare the port with:
//
//   node tools/pictures.mjs OUT_FOLDER name:key=value,key=value ...
//
// The keys are those of the `native` program, and so is what happens before each picture: one frame when the city is
// ready, then for each picture `steps` frames of `step` seconds from its camera. Needs `playwright` and, in
// tools/node_modules, three.js 0.170.0. CHROMIUM_WEBGL_RENDERER picks the graphics driver where the browser knows it.
import { createRequire } from 'node:module';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const { chromium } = createRequire(import.meta.url)('playwright');
const three = readFileSync(join(here, 'node_modules/three/build/three.module.js'));
const page = resolve(process.env.PAGE || join(here, '../index.html'));

const [out, ...list] = process.argv.slice(2);
const shots = list.map(a => {
  const [name, keys = ''] = a.split(/:(.*)/s);
  return { name, ...Object.fromEntries(keys.split(',').filter(Boolean).map(k => k.split('='))) };
});
mkdirSync(out, { recursive: true });
const pair = s => s.split('x').map(Number);

// cities that differ in more than the camera need a page of their own
const groups = new Map();
for (const s of shots) {
  const k = JSON.stringify([s.place, s.seed, s.light, s.size, s.small]);
  groups.set(k, [...(groups.get(k) || []), s]);
}
const browser = await chromium.launch({ args: ['--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'] });
for (const group of groups.values()) {
  const o = group[0], first = shots[0], small = +o.small > 0, [width, height] = pair(o.size || '1280x800');
  const tab = await browser.newPage({ viewport: { width, height }, deviceScaleFactor: 1 });
  tab.on('pageerror', e => console.log('error', e.stack.slice(0, 900)));
  await tab.route('**/*', r => {
    const u = r.request().url();
    if (u.startsWith('file:')) return r.continue();
    if (u.includes('three')) return r.fulfill({ body: three, contentType: 'text/javascript', headers: { 'access-control-allow-origin': '*' } });
    return r.abort();
  });
  const large = { maps: 512, sh0: 4096, sh1: 4096, sky: [6144, 1280], trees: 1, cars: 1, people: 1, card: 1, dofStep: 1, maxPx: 2.6e6 };
  const phone = { maps: 256, sh0: 2048, sh1: 2048, sky: [3072, 768], trees: 0.6, cars: 0.6, people: 0.5, card: 1.6, dofStep: 1.3, maxPx: 1.1e6 };
  const quality = { ...(small ? phone : large), msaa: +(first.samples ?? 4) > 1 ? +(first.samples ?? 4) : 0 };
  if (first.maps) quality.maps = +first.maps;
  if (first.shade) quality.sh0 = quality.sh1 = +first.shade;
  if (first.sky) quality.sky = pair(first.sky);
  await tab.addInitScript(q => { globalThis.TABLETOP = q; }, { still: true, ...quality, seed: +(o.seed || 7), place: o.place || 'river', mode: 0, light: o.light || 'day' });
  const start = Date.now();
  await tab.goto('file://' + page);
  await tab.waitForFunction(() => document.body.classList.contains('ready'), null, { timeout: 500000 });
  console.log(`${o.place || 'river'} ${o.seed || 7} ${o.light || 'day'}: ready after ${((Date.now() - start) / 1000).toFixed(1)} s, ${await tab.evaluate(() => document.getElementById('facts').textContent)}`);
  for (const s of group) {
    const t = Date.now();
    const picture = await tab.evaluate(s => {
      const T = globalThis.tabletop, canvas = document.getElementById('view');
      T.setMode(+(s.style || 0), true);
      T.S.blur = +(s.blur ?? 13);
      T.S.pick = null;
      T.U.uView.value = +(s.map || 0);
      if (s.at) {
        const [x, y, z, az, el, d] = s.at.split('/').map(Number);
        Object.assign(T.G, { t: [x, y, z], az, el, d });
      } else {
        const v = T.S.views[s.view || 'overview'];
        if (!v) throw new Error(`no view ${s.view}; there are ${Object.keys(T.S.views)}`);
        Object.assign(T.G, { t: [...v.target], az: v.az, el: v.el, d: v.dist });
      }
      for (let i = 0; i < Math.max(1, +(s.steps || 1)); i++) T.frame(performance.now(), +(s.step || 0.016));
      return canvas.toDataURL('image/png');
    }, s);
    writeFileSync(join(out, s.name + '.png'), Buffer.from(picture.split(',')[1], 'base64'));
    console.log(`  ${s.name}: ${Date.now() - t} ms`);
  }
  await tab.close();
}
await browser.close();
