// node tools/frames.js [detail 0..2] [width] [height]
//
// Draws real frames in Chromium by day, on a rainy night, in a resized window and after a change of detail.
// It fails on any warning or error, such as a shader or a call that WebGPU refuses. Look at shots/ for the pictures.
// In software this takes a minute or two, and the times say nothing about a graphics card.
const { start, settled, tally, shots } = require("./page.js");
const [detail = "0", width = "400", height = "225"] = process.argv.slice(2);

(async () => {
  const site = await start();
  const { check, end } = tally("detail " + detail);
  const page = await (await site.browser.newContext({ viewport: { width: +width, height: +height }, deviceScaleFactor: 1 })).newPage();
  const messages = [];
  page.on("console", (m) => { if (/error|warn/.test(m.type())) messages.push(m.text().slice(0, 900)); });
  page.on("pageerror", (e) => messages.push(e.message.slice(0, 900)));
  await page.addInitScript((detail) => {
    try { localStorage.setItem("yard.quality", detail); } catch { /* not kept, then */ }
    // While the page loads, work is checked but not drawn; after that, step(n) draws n frames.
    const submit = GPUQueue.prototype.submit, done = GPUQueue.prototype.onSubmittedWorkDone;
    window.live = false;
    GPUQueue.prototype.submit = function (list) { if (live) submit.call(this, list); };
    GPUQueue.prototype.onSubmittedWorkDone = function () { return live ? done.call(this) : Promise.resolve(); };
    const real = GPUAdapter.prototype.requestDevice;
    GPUAdapter.prototype.requestDevice = async function (o) { return (window.device = await real.call(this, o)); };
    const waiting = [];
    window.requestAnimationFrame = (f) => waiting.push(f);
    window.step = async (n) => {
      const t = performance.now();
      for (let i = 0; i < n; i++) {
        waiting.splice(0).forEach((f) => f(performance.now()));
        await device.queue.onSubmittedWorkDone();
      }
      return Math.round((performance.now() - t) / n);
    };
  }, detail);
  const draw = async (what, n) => {
    const ms = await page.evaluate((n) => step(n), n);
    await page.screenshot({ path: `${shots}/detail${detail}-${what.replaceAll(" ", "-")}.png` });
    check(what, messages.length === 0, messages.length ? messages.splice(0).slice(0, 3).join(" | ") : ms + " ms a frame in software");
  };
  try {
    await page.goto(site.url);
    await settled(page, { polling: 150 });
    await page.evaluate(() => { document.getElementById("cover").hidden = true; live = true; });
    await draw("day", 5);
    await page.evaluate(() => { const s = yard(); s.place(1); s.set_control("hour", 20); s.set_control("rain", 1); for (let i = 0; i < 90; i++) s.tick(100); });
    await draw("rainy night", 4);
    await page.setViewportSize({ width: Math.round(width * 0.7), height: +height });
    await page.waitForTimeout(200);
    await draw("resized", 1);
    check("in full", await page.evaluate(() => { const c = document.getElementById("view"); return c.width === innerWidth && c.height === innerHeight; }));
    await page.evaluate((n) => yard().set_control("quality", n), detail === "0" ? 1 : 0);
    if (detail === "0") { // for more than the lowest, another yard is grown
      await page.evaluate(() => step(1));
      await settled(page, { polling: 150 });
    }
    await draw("detail changed", 2);
    end();
  } finally { await site.stop(); }
})().catch((e) => { console.error(e); process.exit(1); });
