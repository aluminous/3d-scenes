// Draws the lettering of the city (stencil figures, shop names, letters for plates and signs) with the original's own code in a
// browser and packs it into core/src/assets/lettering.bin. Only needed when the lettering changes. Needs Playwright.
//
//     node tools/lettering.mjs
//
// Packed: for each picture width and height in 2 bytes each, then bytes. A byte holds a shade from 0 to 15 in its upper half and
// in its lower half how many pixels have it, less one; 15 there means that another byte follows with the number less 16.
import { createServer } from 'node:http';
import { mkdir, readFile, writeFile } from 'node:fs/promises';
import { createRequire } from 'node:module';

const { chromium } = createRequire(import.meta.url)('playwright');
const root = new URL('../', import.meta.url);
const server = createServer(async (request, answer) => {
  const { url } = request;
  try {
    const body = url === '/' ? '<!DOCTYPE html>' : await readFile(new URL('.' + url, root));
    answer.writeHead(200, { 'content-type': url.endsWith('.js') ? 'text/javascript' : 'text/html' }).end(body);
  } catch {
    answer.writeHead(404).end();
  }
}).listen(0);
const browser = await chromium.launch();
const page = await browser.newPage();
await page.goto(`http://localhost:${server.address().port}/`);

const pictures = await page.evaluate(async () => {
  const { Renderer } = await import('/js/renderer.js');
  // a graphics card that does nothing but keep every canvas it is given
  const seen = [];
  const keep = (...given) => {
    const canvas = given.at(-1);
    if (canvas instanceof HTMLCanvasElement) seen.push(canvas);
  };
  const gl = new Proxy({}, {
    get(_, name) {
      if (/^[A-Z]/.test(name)) return 0;
      return name === 'texImage2D' ? keep : () => 0;
    },
  });
  const progs = new Proxy({}, { get: () => ({ p: 0, u: {} }) });
  Object.assign(Object.create(Renderer.prototype), { gl, canvas: { width: 1, height: 1 }, progs }).bake();
  return seen.map(canvas => {
    const { width: w, height: h } = canvas;
    const { data } = canvas.getContext('2d').getImageData(0, 0, w, h);
    return { w, h, gray: [...data].filter((_, i) => i % 4 === 0) };
  });
});

const out = [];
for (const { w, h, gray } of pictures) {
  out.push(w & 255, w >> 8, h & 255, h >> 8);
  const shade = gray.map(v => Math.round(v / 17));
  for (let i = 0; i < shade.length;) {
    let n = 1;
    while (n < 271 && shade[i + n] === shade[i]) n++;
    out.push(shade[i] << 4 | Math.min(n - 1, 15));
    if (n > 15) out.push(n - 16);
    i += n;
  }
}
await mkdir(new URL('core/src/assets/', root), { recursive: true });
await writeFile(new URL('core/src/assets/lettering.bin', root), Uint8Array.from(out));
console.log(pictures.map(p => `${p.w} x ${p.h}`).join(', '), out.length, 'bytes');
await browser.close();
server.close();
