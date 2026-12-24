// node tools/speed.mjs <folder of a page> [quality] [cube] [width] [height] [frames]
//
// How long a page takes to draw a frame in software: webgl for the original, web/dist for the port. Tells the median of 7
// frames, and how much time all processors spent on it, other programs included, so keep the machine quiet. Chromium has
// one software driver for WebGL and another for WebGPU, so the times of the two pages do not compare with each other.

import os from 'node:os';
import { open, serve, stop } from './browser.mjs';

const [folder, quality = 'low', cube = 'sand', width = 390, height = 844, frames = 7] = process.argv.slice(2);
const size = [Number(width), Number(height)];
const page = await open(`${await serve(folder)}?quality=${quality}&cube=${cube}`, { gpu: 'webgpu', size, only: cube });

// Two seconds into the scene, frame() draws and waits until the picture is done
await page.evaluate(async () => {
  const { app, draw } = await import('/js/main.js');
  await app.start;
  const { sea, world, gl } = app;
  if (sea) {
    const paint = sea.draw.bind(sea);
    sea.draw = sea.work = () => {};
    go(2);
    window.frame = async () => {
      paint();
      await device.queue.onSubmittedWorkDone();
    };
  } else {
    for (let i = 0; i < 120; i++) world.advance(1 / 60);
    app.fit = true;
    go(1 / 60);
    window.frame = () => {
      draw(0);
      gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array(4));
    };
  }
  await frame();
  await frame(); // the first ones take longer
});

const spent = () => os.cpus().reduce((sum, { times }) => sum + times.user + times.nice + times.sys, 0);
const middle = (list) => list.sort((a, b) => a - b)[list.length >> 1];
const times = [], work = [];
for (let i = 0; i < frames; i++) {
  const before = spent();
  times.push(await page.evaluate(async () => {
    const start = performance.now();
    await frame();
    return performance.now() - start;
  }));
  work.push(spent() - before);
}
const [w, h] = await page.evaluate(() => { const { width, height } = document.getElementById('scene'); return [width, height]; });
console.log(`${cube} ${quality} ${w}x${h}: ${middle(times).toFixed()} ms a frame, ${middle(work)} ms on all processors`);
await stop();
