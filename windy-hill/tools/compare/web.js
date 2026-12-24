// Pictures and times of the built web page, in Chromium with WebGPU.
//   node web.js PAGE_FOLDER OUT_FOLDER name:key=value,key=value ...
// Takes the same keys as `native` (see native/src/main.rs).
const {chromium} = require('playwright'), fs = require('fs'), http = require('http'), path = require('path');
const [, , folder, out, ...shots] = process.argv;
const types = {'.html': 'text/html', '.js': 'text/javascript', '.wasm': 'application/wasm'};
const server = http.createServer((q, r) => {
  const file = path.join(folder, path.normalize(new URL(q.url, 'http://x').pathname).replace(/^\/$/, '/index.html'));
  fs.readFile(file, (e, data) => {
    r.writeHead(e ? 404 : 200, {'content-type': types[path.extname(file)] ?? 'text/plain'});
    r.end(data);
  });
});

async function shoot(browser, shot) {
  const [name, list = ''] = shot.split(':');
  const o = Object.fromEntries(list.split(',').filter(Boolean).map(a => a.split('=')));
  const n = (k, d) => o[k] === undefined ? d : +o[k];
  const pair = (k, d) => o[k] ? o[k].split('/').map(Number) : d;
  const [width, height] = (o.size || '1280x720').split('x').map(Number);
  const page = await browser.newPage({viewport: {width, height}});
  page.setDefaultTimeout(600000);
  page.on('pageerror', e => console.log('ERROR', name, e.message));
  page.on('console', m => m.type() === 'error' && console.log(name, m.text().slice(0, 1500)));
  const start = Date.now();
  await page.addInitScript(o => { window.__OPT = o; }, {
    manual: true, dpr: 1, place: n('place', 0), hour: n('hour'), clouds: n('clouds', 3072), blades: n('blades', .8), samples: n('samples', 4),
  });
  await page.goto(`http://localhost:${server.address().port}/`, {waitUntil: 'commit'});
  await page.waitForFunction('window.__hill || /could not|needs|stopped/.test(document.getElementById("loadt")?.textContent)');
  const loaded = Date.now() - start;
  const why = await page.evaluate(() => window.__hill ? null : document.getElementById('loadt').textContent);
  if (why) return console.log(`${name}: ${why}`);
  const r = await page.evaluate(async o => {
    const hill = window.__hill, canvas = document.getElementById('c');
    hill.at(o.time, o.travelled, o.turned);
    hill.wind = o.wind;
    hill.layer = o.layer;
    hill.effort(0, o.blades);
    hill.pose(o.look[0], o.look[1], o.zoom);
    if (o.go !== undefined) hill.go(o.go);
    hill.walk(...o.walk, false);
    if (o.blow) hill.blow(...o.blow, 1);
    const [steps, lift] = [o.step, o.lift].map(s => Math.round(s*60));
    for (let i = 0; i < steps; i++) {
      const k = i/Math.max(steps - lift, 1);
      if (o.point && k < 1) hill.point(...o.point.map((x, j) => x + ((o.to ?? o.point)[j] - x)*k));
      else hill.unpoint();
      hill.step(1/60);
    }
    const once = async () => {
      const t = performance.now();
      hill.draw();
      const picture = canvas.toDataURL('image/png');
      await hill.settled();
      return [performance.now() - t, picture];
    };
    const [first, picture] = await once(), times = [];
    hill.effort(120, o.blades);
    for (let i = 0; i < o.frames; i++) {
      const t = performance.now();
      hill.step(1/60);
      hill.draw();
      await hill.settled();
      times.push(performance.now() - t);
      await new Promise(requestAnimationFrame);
    }
    return {first, picture, times: times.sort((a, b) => a - b)};
  }, {
    time: n('time', 20), travelled: n('travelled', 160), turned: n('turned', 0), wind: n('wind', .5), layer: n('layer', 0),
    blades: n('blades', .8), look: pair('look', [0, 0]), zoom: n('zoom', 1), go: n('go'), walk: pair('walk', [0, 0]), point: pair('point'),
    to: pair('to'), lift: n('lift', 0), blow: pair('blow'),
    step: n('step', 0), frames: n('frames', 0),
  });
  fs.writeFileSync(`${out}/${name}.png`, Buffer.from(r.picture.split(',')[1], 'base64'));
  const times = r.times.length ? `, ${r.times.length} frames: ${r.times[r.times.length >> 1].toFixed(1)} ms each` : '';
  console.log(`${name}: loaded in ${(loaded/1000).toFixed(1)} s, first frame ${r.first.toFixed(0)} ms${times}`);
  await page.close();
}

(async () => {
  await new Promise(r => server.listen(0, r));
  const args = ['--enable-unsafe-webgpu', '--ignore-gpu-blocklist', '--enable-unsafe-swiftshader', '--use-angle=swiftshader', '--enable-features=Vulkan', '--use-vulkan=swiftshader'];
  if (!process.env.VK_DRIVER_FILES) args.push('--use-webgpu-adapter=swiftshader');
  const browser = await chromium.launch({args});
  for (const s of shots) await shoot(browser, s);
  await browser.close();
  server.close();
})();
