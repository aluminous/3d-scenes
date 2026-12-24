// Takes pictures of the original, to compare the port with:
//
//   node tools/pictures.mjs OUT_FOLDER name:key=value,key=value ...
//
// The keys are those of the `native` program, also `frames`, how many to time. So is what happens before each picture:
// one frame when the city is ready, then `steps` frames of `step` seconds from the picture's camera. The page gets the
// maths functions of the port: some houses turn the other way when a last digit differs. Needs `playwright` and, in
// tools/node_modules, three.js 0.170.0. CHROMIUM_WEBGL_RENDERER picks the graphics driver where the browser knows it.
import { createRequire } from 'node:module';
import { mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { powers, script } from './libm.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const { chromium } = createRequire(import.meta.url)('playwright');

// The processor time that the browser has used on all cores, in milliseconds: tells the cost of a frame in a software
// driver even when the machine has other things to do. Only on Linux.
function work() {
  const all = readdirSync('/proc').filter(f => /^\d+$/.test(f)).flatMap(id => {
    try {
      const f = readFileSync(`/proc/${id}/stat`, 'utf8').split(') ').pop().split(' ');
      return [{ id: +id, parent: +f[1], ms: (+f[11] + +f[12]) * 10 }];
    } catch { return []; }
  });
  const under = id => all.filter(p => p.parent === id).reduce((sum, p) => sum + p.ms + under(p.id), 0);
  return under(process.pid);
}
const three = readFileSync(join(here, 'node_modules/three/build/three.module.js'));
const page = resolve(process.env.PAGE || join(here, '../index.html'));
const html = readFileSync(page, 'utf8')
  .replace(/(<script type="module">)(.*?)(<\/script>)/s, (_, a, js, b) => a + powers(js) + b)
  .replace('<head>', () => `<head><script>${script}</script>`);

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
    if (u.startsWith('file:')) return r.fulfill({ body: html, contentType: 'text/html; charset=utf-8' });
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
    const taken = Date.now() - t, before = work();
    const times = +(s.frames || 0) && await tab.evaluate(s => {
      const T = globalThis.tabletop, gl = document.getElementById('view').getContext('webgl2'), pixel = new Uint8Array(4);
      return Array.from({ length: +s.frames }, () => {
        const start = performance.now();
        T.frame(performance.now(), +(s.step || 0.016));
        const told = performance.now() - start;
        gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, pixel); // waits until the frame is done
        return [told, performance.now() - start];
      }).sort((a, b) => a[1] - b[1])[s.frames >> 1];
    }, s);
    console.log(`  ${s.name}: ${taken} ms` + (times ? `, ${s.frames} frames: ${times[1].toFixed(1)} ms each, ${times[0].toFixed(1)} ms of it in the script, `
      + `${((work() - before) / s.frames).toFixed(0)} ms of work` : ''));
  }
  await tab.close();
}
await browser.close();
