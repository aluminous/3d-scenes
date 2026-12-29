// The controls as the app shows them, for every scene that is in it: wallpaper-app/android/panel.html with a phone that is made up.
import { execFileSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { after, before, test } from "node:test";
import assert from "node:assert/strict";

const root = new URL("../../", import.meta.url);
const text = (path) => readFileSync(new URL(path, root), "utf8");
const plain = (name) => text(`controls/web/${name}`).replace(/^(import .*|export )/gm, "");
const PAGE = text("wallpaper-app/android/panel.html").replace("/*panel.css*/", () => text("controls/web/panel.css"))
  .replace("/*panel.js*/", () => ["hands.js", "panel.js"].map(plain).join("\n"));
const SCENES = readdirSync(new URL("wallpaper-app/scenes/", root))
  .map((name) => [`${name}/wallpaper/scene.json`, `wallpaper-app/scenes/${name}/wallpaper/scene.json`].find((f) => existsSync(new URL(f, root))))
  .map((file) => JSON.parse(execFileSync("python3", ["wallpaper-app/tools/inline.py", file], { cwd: root, encoding: "utf8", maxBuffer: 1e8 })));

let playwright, browser;
try { playwright = createRequire(import.meta.url)("playwright"); } catch { /* then all of it is skipped */ }
before(async () => { browser = await playwright?.chromium.launch(); });
after(() => browser?.close());

/** What Panel.java says of a scene in which everything is as it was at first. */
function state({ settings, uses }) {
  const v = { quality: 1, rate: 30, overlay: 0, benchmark: 1 };
  for (const s of settings) v[s.id] = s.default;
  if (uses.includes("hour")) Object.assign(v, { day: 1, hour: 12 });
  if (uses.includes("tilt") || uses.includes("down")) v.motion = 1;
  if (uses.includes("resolution")) v.resolution = 0;
  if (uses.includes("rays")) v.rays = 0;
  if (uses.includes("gsr2")) Object.assign(v, { gsr2: 0, license: 1 });
  return v;
}

for (const about of SCENES) test(`${about.name}: everything that can be set is there`, { skip: !playwright && "no Playwright" }, async () => {
  const page = await browser.newPage({ viewport: { width: 360, height: 780 }, hasTouch: true, isMobile: true }), errors = [];
  page.on("pageerror", (e) => errors.push(e.message));
  const values = state(about);
  await page.addInitScript(([about, values]) => {
    window.calls = [];
    window.Phone = {
      about: () => JSON.stringify({ ...about, hands: about.about }), state: () => JSON.stringify({ values, refuses: {} }),
      set(id, v) { values[id] = v; calls.push([id, v]); },
      act(id) { calls.push([id]); }, aside() {}, regions() {}, ready() { window.stands = true; }, fail(why) { throw Error(why); },
    };
  }, [about, values]);
  await page.route("https://scenes.invalid/", (r) => r.fulfill({ contentType: "text/html", body: PAGE }));
  await page.goto("https://scenes.invalid/");
  await page.waitForFunction("window.stands");
  // what the scene is stands behind the "i", and nothing of it is shown unasked
  const help = page.locator(".help"), info = page.locator("h1 .ask");
  assert.ok(await help.isHidden() && await page.locator(".word").isHidden());
  await info.tap();
  assert.match(await help.innerText(), new RegExp(about.about.slice(0, 20)));
  const [i, h, bar] = await Promise.all([info, help, page.locator("#use")].map((e) => e.boundingBox()));
  assert.ok(h.y >= i.y + 30 && h.y >= bar.y + bar.height && h.x >= 0 && h.x + h.width <= 360, "the card lies below the title");
  await info.tap();
  assert.ok(await help.isHidden());
  // the names of the sections all have room, and so has each choice
  const cut = () => page.evaluate(() => [...document.querySelectorAll(".tabs, .choices:not(.strip)")].filter((e) => {
    const all = [...e.children].filter((b) => b.checkVisibility()), rows = Map.groupBy(all, (b) => b.offsetTop);
    // nothing sticks out, and no choice is left over on a line of its own
    return e.scrollWidth > e.clientWidth + 1 || !e.matches(".grid, .acts") && rows.size > 1 && [...rows.values()].at(-1).length < rows.values().next().value.length;
  }).map((e) => e.textContent));
  assert.deepEqual(await cut(), []);
  const seen = new Set();
  for (const { name } of about.sections) {
    const tab = page.locator(".tabs button", { hasText: name });
    if (!(await tab.isVisible())) continue; // nothing in it is for the app
    if (await tab.getAttribute("aria-expanded") !== "true") await tab.tap();
    assert.deepEqual(await cut(), []);
    for (const id of await page.locator(".control:visible").evaluateAll((all) => all.map((e) => e.dataset.id))) {
      seen.add(id);
      const c = page.locator(`[data-id="${id}"]`), slider = c.locator("input");
      await page.evaluate("calls.length = 0");
      if (id === "tools") await c.locator("button").first().tap();
      else if (await slider.count()) await slider.fill(await slider.getAttribute("max"));
      else await c.locator("button[aria-pressed=false]").last().tap();
      const [call] = await page.evaluate("calls");
      if (id === "tools") assert.deepEqual(call, ["benchmark"]);
      else {
        assert.equal(call[0], id);
        const s = about.settings.find((s) => s.id === id);
        if (s) assert.equal(call[1], s.choices ? s.choices.length - 1 - (s.default === s.choices.length - 1) : s.to, id);
      }
    }
  }
  const wanted = new Set(Object.keys(values).filter((id) => id !== "benchmark" && id !== "license").concat("tools"));
  assert.deepEqual([...seen].sort(), [...wanted].sort());
  // the pictures have come along, and can be drawn
  const pictures = await page.locator(".pictures span").evaluateAll((all) => Promise.all(all.map(async (e) => {
    const image = new Image();
    image.src = getComputedStyle(e).backgroundImage.slice(5, -2);
    await image.decode();
    return image.naturalWidth;
  })));
  const pictured = about.live?.find((l) => l.pictures);
  assert.equal(pictures.length, pictured ? about.settings.find((s) => s.id === pictured.id).choices.length : 0);
  assert.ok(pictures.every(Boolean));
  assert.deepEqual(errors, []);
  await page.close();
});
