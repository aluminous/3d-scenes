// The controls of a page, tried in a browser with a pretend scene. Needs Playwright with a Chromium; without them it is skipped.
import assert from "node:assert/strict";
import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { after, before, test } from "node:test";

let chromium;
try { ({ chromium } = createRequire(import.meta.url)("playwright")); } catch { /* then without */ }

const ABOUT = {
  settings: [
    { id: "place", name: "Place", choices: ["Here", "There", "Another each time"], default: 0, wallpaper_only: ["Another each time"] },
    { id: "wind", name: "Wind", from: 0, to: 1, default: 0.5 },
    { id: "often", name: "Land", choices: ["One", "Two"], default: 0, wallpaper_only: true },
  ],
  live: [
    { id: "place", default: 1 },
    { id: "view", name: "View", choices: [], changes: true },
    { id: "swell", name: "Swell", from: 0, to: 2, unit: "m", default: 1 },
    { id: "surf", name: "Surf", from: 0.2, to: 1.6, default: 1 },
    { id: "sea", name: "Sea", from: 0, to: 1, words: [[0.3, "Calm"], [1, "Gale"]], default: 0.2 },
    { id: "map", name: "Map", own: true },
    { id: "lost", name: "Not on this page", own: true },
    { id: "land", name: "Shape", actions: [{ id: "generate", name: "Generate" }, { id: "first", name: "Back" }] },
    ...Array.from({ length: 12 }, (_, i) => ({ id: `s${i}`, name: `Slider ${i}`, from: 0, to: 1, default: 0 })),
  ],
  sections: [
    { name: "Place", controls: ["place", "view", "sea", "map", "lost"] },
    { name: "Weather", controls: ["hour", "wind", "swell", "surf", ...Array.from({ length: 12 }, (_, i) => `s${i}`)] },
    { name: "Terrain", controls: ["land"] },
    { name: "Performance", controls: ["resolution"] },
  ],
};
const PAGE = `<!DOCTYPE html><link rel="stylesheet" href="panel.css">
<style>:root{--ink:#fff;--paper:#222;--accent:#f80;--round:10px}*{box-sizing:border-box}canvas{position:fixed;inset:0;width:100%;height:100%}</style>
<canvas tabindex="0"></canvas><script type="module">
import { panel } from "./panel.js";
const is = { hour: 9, first: 0, view: 0 }, calls = [], views = ["Near", "Far"];
const scene = { set_control(id, v) { calls.push([id, v]); is[id] = v; }, act(id) { calls.push([id]); }, control: (id) => is[id], news: () => is.news, choices: () => views };
const kept = { resolution: 0.5 };
const keep = { get: (k, other) => kept[k] ?? other, set: (k, v) => { kept[k] = v; } };
const p = panel({ about: ${JSON.stringify(ABOUT)}, scene: () => scene, canvas: document.querySelector("canvas"), keep, own: { map: Object.assign(document.createElement("button"), { textContent: "The map" }) } });
p.restore();
addEventListener("keydown", (e) => { if (e.code === "KeyH") p.toggle(); });
Object.assign(window, { is, calls, kept, p, views });
(function look(t) { p.look(t); requestAnimationFrame(look); })(0);
</script>`;

let browser, server, page;
before(async () => {
  if (!chromium) return;
  server = createServer(async (q, a) => {
    const name = q.url.slice(1);
    const file = ["panel.js", "panel.css", "hands.js"].includes(name) && await readFile(new URL(`../web/${name}`, import.meta.url));
    a.setHeader("Content-Type", name.endsWith(".js") ? "text/javascript" : name.endsWith(".css") ? "text/css" : "text/html");
    a.end(file || PAGE);
  }).listen(0, "127.0.0.1");
  await new Promise((r) => server.once("listening", r));
  browser = await chromium.launch();
});
after(async () => { await browser?.close(); server?.close(); });

const it = (name, run) => test(name, { skip: !chromium && "no Playwright here" }, async () => {
  page = await browser.newPage({ viewport: { width: 390, height: 700 } });
  const wrong = [];
  page.on("pageerror", (e) => wrong.push(String(e)));
  await page.goto(`http://127.0.0.1:${server.address().port}/`);
  await page.waitForFunction(() => window.p);
  try { await run(); } finally { await page.close(); }
  assert.deepEqual(wrong, []);
});
const tab = (name) => page.locator(".tabs button", { hasText: name });
const control = (id) => page.locator(`.control[data-id=${id}]`);

it("one section is open at a time, without what is only for a wallpaper", async () => {
  assert.deepEqual(await control("place").getByRole("button").allTextContents(), ["Here", "There"]);
  assert.equal(await control("often").count(), 0);
  await tab("Weather").click();
  assert.ok(await control("wind").isVisible());
  assert.ok(!await control("place").isVisible());
});

it("the scene is told how all stood, also what was kept", async () => {
  assert.deepEqual(await page.evaluate(() => [is.place, is.wind, is.resolution, is.hour]), [1, 0.5, 0.5, 9]);
});

for (const [how, go, back] of [
  ["the picture and the button", () => page.evaluate(() => p.tapped()), () => page.locator(".back").click()],
  ["the key H", () => page.keyboard.press("h"), () => page.keyboard.press("h")],
]) it(`back to the same control: ${how}`, async () => {
  await tab("Weather").click();
  await control("s8").locator("input").focus();
  await page.keyboard.press("ArrowRight");
  const top = await page.locator(".sheet").evaluate((e) => e.scrollTop);
  assert.ok(top > 0);
  await go();
  assert.ok(!await page.locator(".sheet").isVisible());
  assert.match(await page.locator(".back").textContent(), /Slider 8.*1/);
  assert.equal(await page.evaluate(() => document.activeElement.tagName), "CANVAS");
  await back();
  assert.ok(await control("s8").isVisible());
  assert.ok(Math.abs(await page.locator(".sheet").evaluate((e) => e.scrollTop) - top) < 2);
  if (how.includes("key")) {
    await page.keyboard.press("ArrowRight"); // and it can be changed right away
    assert.ok(Math.abs(await page.evaluate(() => is.s8) - 0.02) < 1e-6);
  }
});

it("each section is as it was left", async () => {
  await tab("Weather").click();
  await page.locator(".sheet").evaluate((e) => { e.scrollTop = 200; });
  await tab("Terrain").click();
  await tab("Weather").click();
  assert.equal(await page.locator(".sheet").evaluate((e) => e.scrollTop), 200);
});

it("a slider that is held stands alone", async () => {
  await tab("Weather").click();
  const box = await control("wind").locator("input").boundingBox();
  const seen = (id) => control(id).evaluate((e) => getComputedStyle(e).opacity);
  await page.mouse.move(box.x + 50, box.y + 20);
  await page.mouse.down();
  await page.waitForTimeout(250);
  assert.deepEqual([await seen("wind"), await seen("hour")], ["1", "0"]);
  await page.mouse.up();
  await page.waitForTimeout(250);
  assert.equal(await seen("hour"), "1");
});

it("the scene has the last word", async () => {
  await page.evaluate(() => { is.place = 0; is.news = "Growing: 40 %"; });
  await page.waitForTimeout(250);
  assert.equal(await control("place").locator("[aria-pressed=true]").textContent(), "Here");
  assert.equal(await page.locator(".word").textContent(), "Growing: 40 %");
  await control("place").getByText("Here", { exact: true }).click(); // to go there once more
  assert.deepEqual(await page.evaluate(() => calls.at(-1)), ["place", 0]);
  await tab("Terrain").click();
  assert.ok(await page.getByText("Back", { exact: true }).isDisabled());
});

it("shows the choices that the scene has just now", async () => {
  const names = () => page.locator("[data-id=view] button").allInnerTexts();
  assert.deepEqual(await names(), ["Near", "Far"]);
  await page.click("[data-id=view] button:text-is('Far')");
  assert.equal(await page.evaluate("is.view"), 1);
  await page.evaluate("views.splice(0, 2, 'Roof', 'Bridge', 'Gate')");
  await page.waitForTimeout(250);
  assert.deepEqual(await names(), ["Roof", "Bridge", "Gate"]);
  assert.equal(await page.getAttribute("[data-id=view] button:text-is('Bridge')", "aria-pressed"), "true");
});

it("names the unit of a slider", async () => {
  await page.click(".tabs button:text-is('Weather')");
  assert.equal(await page.innerText("[data-id=swell] output"), "1\u00a0m");
});

it("a slider reaches its end", async () => {
  await page.click(".tabs button:text-is('Weather')");
  await control("surf").locator("input").focus();
  await page.keyboard.press("End");
  assert.equal(await page.evaluate(() => is.surf), 1.6);
});

it("a slider can speak in words, and a page can put in something of its own", async () => {
  assert.equal(await control("sea").locator("output").textContent(), "Calm");
  await control("sea").locator("input").fill("0.9");
  assert.equal(await control("sea").locator("output").textContent(), "Gale");
  assert.equal(await control("lost").count(), 0);
  await control("map").getByRole("button").click();
  await page.keyboard.press("h");
  assert.match(await page.locator(".back").textContent(), /^Map/);
  await page.locator(".back").click();
  assert.ok(await control("map").isVisible());
});

it("what is said while there is news comes after it", async () => {
  const word = () => page.locator(".word").textContent();
  await page.evaluate(() => { is.news = "Growing: 90 %"; });
  await page.waitForTimeout(250);
  await page.evaluate(() => p.say("Drag to look around.", 900));
  assert.equal(await word(), "Growing: 90 %");
  await page.evaluate(() => { is.news = undefined; });
  await page.waitForTimeout(250);
  assert.equal(await word(), "Drag to look around.");
  await page.waitForTimeout(900);
  assert.ok(await page.locator(".word").isHidden());
});

it("what the scene is, is there for those who ask", async () => {
  await page.evaluate(() => p.help("A sea of sand.", "Drag to look around."));
  const help = page.locator(".help"), info = page.locator(".ask");
  assert.ok(await help.isHidden());
  await info.click(); // without a title it is in the bar
  assert.equal(await help.innerText(), "A sea of sand.\n\nDrag to look around.");
  await page.keyboard.press("Escape");
  assert.ok(await help.isHidden() && await page.locator(".bar").isVisible());
  await info.click();
  await page.evaluate(() => p.tapped());
  assert.ok(await help.isHidden() && await page.locator(".bar").isHidden());
  await page.evaluate(() => { p.toggle(); p.help("Another one."); });
  assert.equal(await info.count(), 1);
});
