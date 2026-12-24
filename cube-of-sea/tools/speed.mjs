// node tools/speed.mjs [quality] [width] [height]
//
// Opens web/dist with #speed at the end of its address, and prints what the page then finds out: how long a frame of
// each cube takes, with WebGL and with WebGPU. Here Chromium draws in software, with one driver for WebGL and another one
// for WebGPU, so the two columns only compare with those of another run. Keep the machine quiet.

import { open, serve, stop } from './browser.mjs';

const [quality = 'low', width = 300, height = 420] = process.argv.slice(2);
const site = `${await serve('web/dist')}?quality=${quality}#speed`;
const page = await open(site, { gpu: 'webgpu', size: [Number(width), Number(height)], live: true });
await page.waitForFunction(() => 'done' in (document.getElementById('speed')?.dataset ?? {}), null, { polling: 500, timeout: 0 });
console.log(await page.evaluate(() => document.getElementById('speed').innerText));
await stop();
