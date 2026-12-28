// node tools/fallbacks.js
//
// What a visitor sees when the scene cannot run: no WebGPU, no graphics card, or a card that goes away.
const { start, settled, fetched, tally, shots } = require("./page.js");

(async () => {
  const site = await start();
  const { check, end } = tally("fallbacks");
  const open = async (width, height, before) => {
    const page = await (await site.browser.newContext({ viewport: { width, height }, deviceScaleFactor: 1 })).newPage();
    page.errors = [];
    page.on("pageerror", (e) => page.errors.push(e.message));
    await page.addInitScript(before);
    await page.goto(site.url);
    return page;
  };
  const noWebgpu = async () => {
    const page = await open(390, 780, () => {
      Object.defineProperty(Navigator.prototype, "gpu", { get: () => undefined });
      const real = setInterval;
      window.setInterval = (f, ms) => real(f, Math.min(ms, 700)); // the pictures take turns faster
    });
    await settled(page);
    check("without WebGPU it says so", /cannot draw/.test(await page.textContent("#say")));
    check("and what helps", /WebGPU/.test(await page.textContent("#more")));
    check("the program stays where it is", await fetched(page) === 0);
    const first = await page.getAttribute("#still", "src");
    check("pictures take turns", await page.waitForFunction((was) => document.getElementById("still").getAttribute("src") !== was, first, { timeout: 5000 }).then(() => true, () => false));
    check("and load", await page.waitForFunction(() => { const i = document.getElementById("still"); return i.complete && i.naturalWidth > 0; }, null, { timeout: 3000 }).then(() => true, () => false));
    check("the text fits a phone", await page.evaluate(() =>
      document.documentElement.scrollWidth <= innerWidth && document.querySelector(".card").getBoundingClientRect().top > 0));
    check("no script errors", page.errors.length === 0, page.errors.join(" | "));
    await page.screenshot({ path: shots + "/no-webgpu.png" });
  };
  const noCard = async () => {
    const page = await open(900, 560, () => { GPU.prototype.requestAdapter = async () => null; });
    await settled(page);
    check("without a graphics card it says so", /No graphics card/.test(await page.textContent("#say")));
    check("and offers another try", await page.isVisible("#more button"));
    await page.screenshot({ path: shots + "/no-card.png" });
  };
  const refused = async () => {
    const page = await open(900, 560, () => { GPUAdapter.prototype.requestDevice = async () => { throw new TypeError("Failed to execute 'requestDevice' on 'GPUAdapter'"); }; });
    await settled(page);
    check("another refusal is not blamed on the settings", /would not open/.test(await page.textContent("#say")) && /requestDevice/.test(await page.textContent("#more")));
  };
  const lostCard = async () => {
    const page = await open(700, 400, () => {
      try { localStorage.setItem("yard.quality", "0"); } catch { /* not kept, then */ }
      GPUQueue.prototype.submit = function () {};
      GPUQueue.prototype.onSubmittedWorkDone = () => Promise.resolve();
      const real = GPUAdapter.prototype.requestDevice;
      GPUAdapter.prototype.requestDevice = async function (o) { return (window.device = await real.call(this, o)); };
    });
    await settled(page);
    await page.waitForFunction(() => document.getElementById("cover").hidden, null, { timeout: 10000 });
    await page.evaluate(() => device.destroy());
    await page.waitForTimeout(700);
    check("a card lost along the way is explained, in view",
      /interrupted/.test(await page.textContent("#say")) && await page.isVisible("#more button"));
  };
  try { await Promise.all([noWebgpu(), noCard(), refused(), lostCard()]); end(); }
  finally { await site.stop(); }
})().catch((e) => { console.error(e); process.exit(1); });
