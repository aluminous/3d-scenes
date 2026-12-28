// node tools/controls.js [desk] [phone] [link] [kept] [sizes]
//
// Uses the page as a visitor would, with mouse, keyboard and touch, and checks that the scene follows.
// Time moves on but nothing is drawn: in software a frame takes seconds.
const { start, settled, fetched, tally, shots } = require("./page.js");

async function visit(site, { hash = "", phone = false, before, during } = {}) {
  const context = await site.browser.newContext(phone
    ? { viewport: { width: 390, height: 780 }, deviceScaleFactor: 1, hasTouch: true, isMobile: true }
    : { viewport: { width: 1100, height: 640 }, deviceScaleFactor: 1 });
  const page = await context.newPage();
  const errors = [];
  page.on("console", (m) => { if (m.type() === "error") errors.push(m.text().slice(0, 400)); });
  page.on("pageerror", (e) => errors.push(e.message.slice(0, 400)));
  await page.addInitScript(() => {
    try { localStorage.setItem("yard.quality", "0"); } catch { /* not kept, then */ }
    GPUQueue.prototype.submit = function () {}; // checked by the browser, never drawn
    GPUQueue.prototype.onSubmittedWorkDone = () => Promise.resolve();
  });
  if (before) await page.addInitScript(before);
  await page.goto(site.url + hash);
  await during?.(page);
  await settled(page);
  await page.waitForTimeout(400);
  await page.evaluate(() => { yard().frame = function (ms) { this.tick(ms); return true; }; });
  // [x, y, z, heading, tilt, 1 in flight, 1 off the ground, doors ajar]
  const pose = () => page.evaluate(() => [...yard().pose()]);
  return {
    page, errors, pose,
    hour: () => page.evaluate(() => yard().hour()),
    wait: (ms) => page.waitForTimeout(ms),
    landed: () => page.waitForFunction(() => yard().pose()[5] === 0, null, { timeout: 15000 }),
    // true once this holds in the page, however slow the machine is just now
    soon: (what, about) => page.waitForFunction(what, about, { timeout: 15000 }).then(() => true, () => false),
    // where the visitor stands once they have not moved for eight frames
    rest: async () => {
      await page.evaluate(() => new Promise((go) => {
        let was = "", still = 0, left = 600;
        const look = () => {
          const at = [...yard().pose()].map((v) => v.toFixed(3)).join();
          still = at === was ? still + 1 : 0;
          was = at;
          if (still < 8 && left--) requestAnimationFrame(look); else go();
        };
        look();
      }));
      return pose();
    },
    pressed: async (what) => (await page.getAttribute(what, "aria-pressed")) === "true",
  };
}
const apart = (a, b) => Math.hypot(a[0] - b[0], a[2] - b[2]);
const VIEW = (n) => `[data-id=view] button:nth-child(${n})`;
const section = async (page, name) => { const tab = page.locator(`.tabs button:text-is("${name}")`); if (await tab.getAttribute("aria-expanded") !== "true") await tab.click(); };
/** The button of a switch that turns it on, which is also the one that is pressed then. */
const ON = (id) => `[data-id=${id}] button:nth-child(2)`, OFF = (id) => `[data-id=${id}] button:nth-child(1)`;
const metres = (x) => x.toFixed(2) + " m";

async function desk(site, check) {
  const { page, errors, pose, hour, wait, landed, pressed, soon, rest } = await visit(site);
  const drag = async (dx, dy, steps) => {
    await page.mouse.move(500, 300); await page.mouse.down();
    await page.mouse.move(500 + dx, 300 + dy, { steps }); await wait(80); await page.mouse.up();
  };
  await page.screenshot({ path: shots + "/desk.png" });
  check("the program comes once", await fetched(page) === 1);

  let a = await pose();
  await drag(120, 30, 6); await wait(700);
  let b = await pose();
  check("dragging right turns the view left", b[3] < a[3] - 0.1);
  check("dragging down tilts it up", b[4] > a[4]);

  a = await pose();
  await page.keyboard.down("w");
  check("W walks", await soon(([x, , z]) => Math.hypot(yard().pose()[0] - x, yard().pose()[2] - z) > 3, a));
  await page.keyboard.up("w");
  b = await rest();
  await section(page, "Place");
  check("no viewpoint is marked after leaving it", await soon(() => !document.querySelector("[data-id=view] [aria-pressed=true]")));
  await page.keyboard.down("e"); await wait(900); await page.keyboard.up("e"); await wait(100);
  a = await pose();
  check("E rises", a[1] > b[1] + 1 && a[6] === 1, metres(a[1] - b[1]));
  await page.keyboard.down("ArrowRight"); await wait(500); await page.keyboard.up("ArrowRight"); await wait(700);
  b = await pose();
  check("the right arrow turns the view right, on the spot", b[3] > a[3] + 0.1 && apart(a, b) < 0.1);

  await page.click(VIEW(2)); await wait(300);
  check("a viewpoint button starts a flight", (await pose())[5] === 1);
  check("and is marked", await pressed(VIEW(2)));
  await landed();
  check("it ends in the courtyard", apart(await pose(), [-5, 0, 4.5]) < 0.3);
  check("the address follows", await page.evaluate(() => location.hash) === "#courtyard");
  await page.keyboard.press("8"); await wait(200);
  check("a number key flies too", (await pose())[5] === 1);
  await landed();

  await section(page, "Weather");
  const bar = await page.locator("[data-id=hour] input").boundingBox();
  await page.mouse.move(bar.x + bar.width * 0.4, bar.y + bar.height / 2); await page.mouse.down();
  await page.mouse.move(bar.x + bar.width * 0.768, bar.y + bar.height / 2, { steps: 4 }); await page.mouse.up();
  const knob = () => page.evaluate(() => Number(document.querySelector("[data-id=hour] input").value));
  const at0 = await knob(); await wait(400);
  check("the slider stays where it was put", await knob() === at0, `${at0} and ${await knob()}`);
  await wait(1200);
  const set = await hour();
  check("and moves the sun", set > 18 && set < 19.2 && Math.abs(set - await knob()) < 0.01, set.toFixed(2));
  const told = (await page.locator("[data-id=hour] output").innerText()).split(":");
  check("the clock agrees", Math.abs(Number(told[0]) + Number(told[1]) / 60 - set) < 0.1, told.join(":"));
  a = await pose();
  await page.keyboard.down("ArrowUp"); await wait(700); await page.keyboard.up("ArrowUp");
  check("the arrows then walk again", apart(a, await pose()) > 0.5 && Math.abs(await hour() - set) < 0.01);
  await page.focus("[data-id=hour] input"); await page.keyboard.press("ArrowRight"); await page.keyboard.press("ArrowRight");
  check("the slider also tells the hour to those who cannot see it", await hour() > set && await (await wait(300), await page.getAttribute("[data-id=hour] input", "aria-valuetext")) === await page.locator("[data-id=hour] output").innerText());
  await page.focus("#view");
  await page.click(ON("passes")); await wait(1500);
  check("time passes when asked to", await hour() > set + 0.02);
  await page.focus("#view");
  await page.keyboard.press("Space"); await wait(300);
  const stopped = await hour(); await wait(900);
  check("Space holds time still", await page.evaluate(() => yard().paused()) && await hour() === stopped);
  await page.keyboard.press("Space"); await wait(900);
  check("and lets it go on", await hour() > stopped);
  await page.click(OFF("passes"));

  await page.click(ON("rain")); await wait(2500);
  check("rain comes on", await page.evaluate(() => yard().air()[1]) > 0.5);
  await page.keyboard.press("Space"); await wait(100);
  check("Space does not press the button again", await pressed(ON("rain")) && await page.evaluate(() => yard().paused()));
  await page.keyboard.press("Space");
  await page.click(OFF("rain"));
  await page.click(ON("sound")); await wait(700);
  check("sound comes on", await pressed(ON("sound")));

  await section(page, "Performance"); await wait(500);
  check("a section opens", await page.isVisible("[data-id=rate]") && !(await page.isVisible("[data-id=rain]")));
  await page.screenshot({ path: shots + "/desk-settings.png" });
  for (const [row, name] of [["resolution", "50 %"], ["rate", "30"]]) {
    await page.click(`[data-id=${row}] button:text-is("${name}")`);
    check(`${row}: one choice is pressed`, await page.locator(`[data-id=${row}] [aria-pressed=true]`).allTextContents().then((t) => t.join()) === name);
  }
  check("both are kept", await page.evaluate(() => localStorage.getItem("yard.resolution") + localStorage.getItem("yard.rate")) === "0.530");
  await wait(300);
  check("half the resolution is drawn", await page.evaluate(() => Math.abs(yard().info()[1] * 2 - document.getElementById("view").width) < 4));
  await page.keyboard.press("Escape");
  check("Escape puts them aside", !(await page.isVisible(".sheet")) && /Frames a second.*30/.test(await page.locator(".back").innerText().then((t) => t.replace(/\n/g, " "))));
  await page.keyboard.press("h");
  check("H leads back to the control used last", await page.isVisible("[data-id=rate]") && await page.evaluate(() => document.activeElement.closest(".control")?.dataset.id) === "rate");
  await page.focus("#view"); await section(page, "Place");

  const at = () => page.evaluate(() => yard().view());
  await page.click(ON("tour")); await wait(200);
  const first = await at(); await wait(3200);
  check("the tour moves on", await pressed(ON("tour")) && await at() !== first);
  await drag(40, 0, 3); await wait(500);
  check("touching the picture ends it", !(await pressed(ON("tour"))));

  await page.keyboard.press("h"); await wait(500);
  check("H hides the controls", !(await page.isVisible(".bar")));
  await page.click(".back"); await wait(500);
  check("and they come back", await page.isVisible(".bar"));

  await page.evaluate(() => yard().place(5)); await wait(300); // before the white box
  a = await pose(); b = a;
  for (let y = 430; y > 250 && b[7] === a[7]; y -= 30) { await page.mouse.click(560, y); await wait(120); b = await pose(); }
  check("a click opens a door", b[7] === a[7] + 1, `${a[7]} to ${b[7]} ajar`);
  await page.reload(); await settled(page); await section(page, "Performance"); await wait(300);
  check("choices are there again on the next visit", await pressed('[data-id=rate] button:text-is("30")') && await pressed('[data-id=resolution] button:text-is("50 %")'));
  await page.mouse.wheel(0, 300); await wait(100);
  check("the wheel does not scroll the page", await page.evaluate(() => scrollY) === 0);
  check("no errors", errors.length === 0, errors.slice(0, 3).join(" | "));
}

async function phone(site, check) {
  const { page, errors, pose, wait, rest } = await visit(site, { phone: true });
  const cdp = await page.context().newCDPSession(page);
  let timestamp; // of the next touch in seconds, or now
  const touch = (type, ...points) => cdp.send("Input.dispatchTouchEvent", { type, timestamp, touchPoints: points.map(([x, y, id]) => ({ x, y, id })) });
  await page.screenshot({ path: shots + "/phone.png" });
  check("nothing is wider than the screen", await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));

  const start = await pose();
  check("an upright screen has a first view and a loading picture of its own", Math.abs(start[3] - 0.21) < 0.02
    && await page.evaluate(() => document.getElementById("still").currentSrc.endsWith("alley-tall.jpg")));
  await touch("touchStart", [80, 520, 1]);
  for (const y of [490, 460]) await touch("touchMove", [80, y, 1]);
  await wait(1300);
  check("the left thumb brings up the stick", await page.isVisible("#stick"));
  const walked = await pose();
  check("and walks", apart(start, walked) > 1, metres(apart(start, walked)));
  await touch("touchStart", [80, 460, 1], [300, 400, 2]);
  for (let x = 286; x > 220; x -= 14) await touch("touchMove", [80, 460, 1], [x, 400, 2]);
  await wait(200);
  check("the right thumb looks meanwhile", Math.abs((await pose())[3] - walked[3]) > 0.1);
  await touch("touchEnd"); await wait(300);
  check("the stick goes away", !(await page.isVisible("#stick")));

  const before = await rest();
  for (const [order, l, r] of [["left", 4, 5], ["right", 7, 6]]) {
    const at = (k) => [[80 - 8 * k, 520 + 8 * k, l], [120 + 8 * k, 480 - 8 * k, r]].sort((a, b) => a[2] - b[2]);
    timestamp = Date.now() / 1000; await touch("touchStart", at(0)[0]);
    timestamp += 0.05; await touch("touchStart", ...at(0)); // at once, however slow the machine is
    timestamp = undefined;
    for (let k = 1; k < 6; k++) await touch("touchMove", ...at(k));
    check(`two fingers at once are a pinch, also at the lower left with the ${order} one first`, !(await page.isVisible("#stick")));
    await touch("touchEnd"); await wait(300);
  }
  check("and walk nowhere", apart(before, await pose()) < 0.05);
  for (let k = 0; k < 6; k++) await touch(k ? "touchMove" : "touchStart", [340 - 16 * k, 300, 8]);
  for (let k = 0; k < 6; k++) { await touch(k ? "touchMove" : "touchStart", [260 - 6 * k, 300, 8], [340 + 6 * k, 380, 9]); await wait(40); }
  const held = await pose();
  await touch("touchEnd"); await wait(500);
  check("the view rests after a pinch", Math.abs((await pose())[3] - held[3]) < 0.01);

  await page.keyboard.press("Escape");
  const low = await pose(), up = await page.locator(".lift [aria-label=Up]").boundingBox();
  await touch("touchStart", [up.x + 20, up.y + 20, 3]); await wait(900); await touch("touchEnd");
  check("the rise button rises", (await pose())[1] > low[1] + 0.8);
  await page.tap(".back"); await page.tap(VIEW(2)); await wait(300);
  check("a tap flies to a viewpoint", (await pose())[5] === 1);

  await page.locator(".tabs button:text-is(\"Performance\")").tap(); await wait(500);
  await page.screenshot({ path: shots + "/phone-settings.png" });
  check("settings fit the screen", await page.evaluate(() => {
    const r = document.querySelector(".panel").getBoundingClientRect();
    return r.left >= 0 && r.right <= innerWidth && r.bottom <= innerHeight;
  }));
  const small = await page.evaluate(() => [...document.querySelectorAll("button, input")].filter((e) => e.offsetParent).filter((e) => {
    const r = e.getBoundingClientRect();
    return Math.round(r.width) < 38 || Math.round(r.height) < 40;
  }).map((e) => e.id || e.textContent));
  check("everything is big enough for a thumb", small.length === 0, small.join(", "));
  check("no errors", errors.length === 0, errors.slice(0, 3).join(" | "));
}

async function link(site, check) {
  const { page, errors, pose, hour, wait, landed, pressed } = await visit(site, { hash: "#harbour", during: (page) => page.setViewportSize({ width: 900, height: 700 }) });
  const a = await pose();
  check("a window resized while loading is filled", await page.evaluate(() => {
    const c = document.getElementById("view");
    return Math.abs(c.width / c.height - innerWidth / innerHeight) < 0.01 && Math.abs(c.width - innerWidth) < 2;
  }));
  check("#harbour opens there", apart(a, [-19, 0, 2]) < 0.4 && a[1] > 14, a.slice(0, 3).map((x) => x.toFixed(1)).join(" "));
  check("at its own hour", Math.abs(await hour() - 18.1) < 0.1);
  check("with its button marked", await pressed(VIEW(8)));
  await page.evaluate(() => { location.hash = "#courtyard"; }); await wait(400);
  check("another link flies on", (await pose())[5] === 1);
  await landed();
  check("and lands in the courtyard", apart(await pose(), [-5, 0, 4.5]) < 0.4);
  check("no errors", errors.length === 0, errors.slice(0, 3).join(" | "));
}

// When the page is updated while open, claude.ai hands its state from the old version to the new one.
async function kept(site, check) {
  let early;
  const { page, errors, pose, hour, wait, pressed } = await visit(site, { before: () => {
    const data = { pose: [-6.0, 1.62, 3.0, 1.1, -0.1], hour: 20.5, own: true, rain: true };
    window.claude = { hot: { data, snapshot(f) { window.state = f; } } };
  }, during: async (page) => { early = await page.evaluate(() => state()); } });
  const a = await pose();
  check("the visitor stays put", apart(a, [-6, 0, 3]) < 0.3 && Math.abs(a[3] - 1.1) < 0.02);
  check("the hour stays", Math.abs(await hour() - 20.5) < 0.1);
  await wait(300);
  check("the rain stays", await pressed(ON("rain")) && await page.evaluate(() => yard().air()[1]) > 0.9);
  check("another update while loading loses nothing", early.pose?.[0] === -6 && early.rain === true);
  const s = await page.evaluate(() => state());
  check("the state is plain data", s.pose.length === 5 && typeof s.hour === "number" && s.own === true && s.rain === true && s.clock === false);
  await page.click(VIEW(8)); await wait(200);
  check("viewpoints still bring their own hour", Math.abs(await hour() - 18.1) < 0.1);
  await section(page, "Weather"); await page.click(ON("passes"));
  check("a running clock is handed on", await page.evaluate(() => state().clock) === true);
  check("no errors", errors.length === 0, errors.slice(0, 3).join(" | "));
}

async function sizes(site, check) {
  for (const [phone, list] of [[true, [[320, 568], [390, 780], [568, 320], [844, 390]]], [false, [[400, 300], [1920, 1080]]]]) {
    const { page } = await visit(site, { phone });
    for (const [width, height] of list) {
      await page.setViewportSize({ width, height });
      for (const name of ["Place", "Weather", "Performance"]) {
        await section(page, name);
        await page.waitForTimeout(200);
        const wrong = await page.evaluate(() => [".sheet", ".bar"].filter((q) => {
          const r = document.querySelector(q).getBoundingClientRect();
          return r.left < 0 || r.top < 0 || r.right > innerWidth || r.bottom > innerHeight;
        }));
        check(`${width} × ${height}: ${name} fits`, wrong.length === 0, wrong.join(", "));
      }
      await page.keyboard.press("Escape");
      check(`${width} × ${height}: the way back and the arrows keep clear of each other`, await page.evaluate(() => {
        const a = document.querySelector(".back").getBoundingClientRect(), b = document.querySelector(".lift").getBoundingClientRect();
        return a.width > 0 && (!b.width || a.right <= b.left || a.top >= b.bottom);
      }));
      await page.locator(".back").click();
    }
  }
}

const all = { desk, phone, link, kept, sizes };
const names = process.argv.slice(2);
(async () => {
  const site = await start();
  try {
    await Promise.all((names.length ? names : Object.keys(all)).map(async (name) => {
      const { check, end } = tally(name);
      await all[name](site, check);
      end();
    }));
  } finally { await site.stop(); }
})().catch((e) => { console.error(e); process.exit(1); });
