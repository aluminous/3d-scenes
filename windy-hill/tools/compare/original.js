// Pictures of the WebGL page, to compare the Rust scene with.
//   node original.js OUT_FOLDER name:key=value,key=value ...
// Takes the same keys as `native` (see native/src/main.rs) and writes
// OUT_FOLDER/name.png for each. With frames=N it also times N frames.
const {chromium} = require('playwright'), fs = require('fs'), path = require('path');
const page_ = 'file://' + path.resolve(__dirname, '../../index.html');
const [, , out, ...shots] = process.argv;

async function shoot(browser, shot) {
  const [name, list = ''] = shot.split(':');
  const o = Object.fromEntries(list.split(',').filter(Boolean).map(a => a.split('=')));
  const n = (k, d) => o[k] === undefined ? d : +o[k];
  const [w, h] = (o.size || '1280x720').split('x').map(Number), [yaw, pitch] = (o.look || '0/0').split('/').map(Number);
  const page = await browser.newPage({viewport: {width: w, height: h}});
  page.setDefaultTimeout(300000);
  page.on('pageerror', e => console.log('ERROR', name, e.message));
  page.on('console', m => m.type() === 'error' && console.log(name, m.text().slice(0, 900)));
  const start = Date.now();
  await page.addInitScript(o => { window.__OPT = o; }, {manual: true, fast: !o.frames, pano: n('clouds', 3072), dpr: 1, dens: n('blades', .8), msaa: n('samples', 4), view: n('place', 0), ...(o.hour === undefined ? {} : {tod: n('hour')})});
  await page.goto(page_, {waitUntil: 'commit'});
  await page.waitForFunction('window.__ready||/could not|needs/.test(document.getElementById("loadt")?.textContent||"")');
  const loaded = Date.now() - start;
  const state = {time: n('time', 20), wind: n('wind', .5), windT: n('travelled', 160), rot: n('turned', 0), layer: n('layer', 0), zoom: n('zoom', 1), zoomT: n('zoom', 1)};
  const pair = k => o[k] ? o[k].split('/').map(Number) : null;
  const r = await page.evaluate(([state, yaw, pitch, step, frames, place, walk, point]) => {
    const {state: s, step: go, render, gl, paintClouds, setView} = window.__w;
    const wait = () => gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array(4));
    Object.assign(s, state, {tour: false});
    s.off.y = s.off.ty = yaw; s.off.p = s.off.tp = pitch;
    if (place !== null) setView(place);
    if (walk) s.keys = {w: +(walk[0] > 0), s: +(walk[0] < 0), d: +(walk[1] > 0), a: +(walk[1] < 0)};
    if (point) { render(); document.getElementById('c').dispatchEvent(new PointerEvent('pointermove', {clientX: point[0]*innerWidth, clientY: point[1]*innerHeight})); }
    for (let i = 0; i < Math.round(step*60); i++) go(1/60);
    const t = performance.now();
    render(); wait();
    const first = performance.now() - t, picture = document.getElementById('c').toDataURL('image/png'), times = [];
    for (let i = 0; i < frames; i++) { const t = performance.now(); go(1/60); paintClouds(2); render(); wait(); times.push(performance.now() - t); }
    return {error: gl.getError(), first, picture, times: times.sort((a, b) => a - b)};
  }, [state, yaw, pitch, n('step', 0), n('frames', 0), n('go', null), pair('walk'), pair('point')]);
  fs.writeFileSync(`${out}/${name}.png`, Buffer.from(r.picture.split(',')[1], 'base64'));
  console.log(`${name}: loaded in ${(loaded/1000).toFixed(1)} s, first frame ${r.first.toFixed(0)} ms${r.error ? ', GL error ' + r.error : ''}${r.times.length ? `, ${r.times.length} frames: ${r.times[r.times.length >> 1].toFixed(1)} ms each` : ''}`);
  await page.close();
}

(async () => {
  const browser = await chromium.launch({args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist']});
  for (const s of shots) await shoot(browser, s);
  await browser.close();
})();
