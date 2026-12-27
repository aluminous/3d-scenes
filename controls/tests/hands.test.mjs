// node --test controls/tests/hands.test.mjs: the page module with a pretend page and a pretend scene.
import { test } from "node:test";
import assert from "node:assert/strict";
import { hands } from "../web/hands.js";

/** Something that events can be sent to. */
function place(more = {}) {
  const calls = {};
  return Object.assign({
    addEventListener: (type, f) => (calls[type] ??= []).push(f),
    send(type, e = {}) {
      const event = { type, target: this, preventDefault() { event.prevented = true; }, ...e };
      for (const f of calls[type] ?? []) f(event);
      return event;
    },
  }, more);
}
const element = (tag) => place({
  hidden: true, style: {}, firstElementChild: { style: {} }, classList: { add() {}, remove() {} }, setPointerCapture() {}, focus() {},
  matches: (list) => list.split(",").some((s) => s.trim().split(/[:[]/)[0] === tag && !(tag === "input" && s.includes(":not([type=range])"))),
});

function page(more = {}) {
  const told = [];
  const scene = new Proxy({}, {
    get: (_, name) => (...a) => {
      told.push([name, ...a]);
      return name === "key" ? /^(Key[WASDEQ]|Arrow|Shift)/.test(a[0]) : name === "thumb" ? page.thumb : undefined;
    },
  });
  page.thumb = [];
  const win = place({ innerWidth: 800, innerHeight: 600 });
  Object.assign(globalThis, { innerWidth: 800, innerHeight: 600, addEventListener: win.addEventListener, document: place({ hidden: false }) });
  Object.defineProperty(globalThis, "navigator", { configurable: true, value: { getGamepads: () => page.pads } });
  page.pads = [null];
  const canvas = element("canvas"), stick = element("div");
  const h = hands({ canvas, scene: () => scene, stick, ...more });
  return { told, win, canvas, stick, h, names: () => told.splice(0).map((t) => t.join(" ")) };
}
const mouse = (x, y, buttons = 1) => ({ pointerId: 1, pointerType: "mouse", buttons, clientX: x, clientY: y, timeStamp: 5 });

test("a drag arrives, and a mouse that only passes by does not drag", () => {
  const { canvas, names } = page();
  canvas.send("pointermove", mouse(1, 2, 0));
  canvas.send("pointerdown", mouse(10, 20));
  canvas.send("pointermove", mouse(30, 20));
  canvas.send("pointerup", mouse(30, 20, 0));
  canvas.send("pointermove", mouse(40, 20, 0));
  assert.deepEqual(names(), ["hover 1 2", "hand_size 800 600", "finger 1 1 0 10 20 5", "finger 1 1 1 30 20 5", "finger 1 1 2 30 20 5", "hover 40 20"]);
  canvas.send("pointerdown", mouse(10, 20, 2));
  assert.equal(names()[1], "finger 1 2 0 10 20 5");
});

test("keys go to the scene, and to the page if it knows more of them", () => {
  const done = [];
  const { win, names } = page({ keys: { Space: () => done.push("space") }, digit: (n) => done.push(n) });
  assert.ok(win.send("keydown", { code: "ArrowLeft" }).prevented);
  win.send("keydown", { code: "Space" });
  win.send("keydown", { code: "Space", repeat: true });
  win.send("keydown", { code: "Digit3" });
  win.send("keydown", { code: "KeyW", ctrlKey: true });
  win.send("keyup", { code: "ArrowLeft" });
  assert.deepEqual(done, ["space", 3]);
  assert.deepEqual(names(), ["key ArrowLeft true", "key Space true", "key Space true", "key Digit3 true", "key ArrowLeft false"]);
});

test("sliders keep their arrows, buttons their space bar", () => {
  const done = [];
  const { win, names } = page({ keys: { Space: () => done.push("space") } });
  assert.ok(!win.send("keydown", { code: "ArrowLeft", target: element("input") }).prevented);
  assert.ok(!win.send("keydown", { code: "Space", target: element("button") }).prevented);
  win.send("keydown", { code: "KeyW", target: element("select") });
  assert.deepEqual([done, names()], [[], []]);
  win.send("keydown", { code: "KeyW", target: element("button") });
  assert.deepEqual(names(), ["key KeyW true"]);
});

test("everything is let go when the page loses the keyboard", () => {
  const { win, canvas, names } = page();
  canvas.send("pointerdown", mouse(10, 20));
  win.send("blur");
  names();
  canvas.send("pointermove", mouse(10, 90));
  assert.deepEqual(names(), ["hover 10 90"]);
});

test("the thumb stick is drawn where the thumb is", () => {
  const { stick, h } = page();
  h.look();
  assert.ok(stick.hidden);
  page.thumb = [100, 200, 0.5, -1];
  h.look();
  assert.deepEqual([stick.hidden, stick.style.left, stick.firstElementChild.style.transform], [false, "100px", "translate(26px, -52px)"]);
  page.thumb = [];
  h.look();
  assert.ok(stick.hidden);
});

test("a game controller is heard, and let go when it is gone", () => {
  const { h, names } = page();
  h.look();
  page.pads = [null, { connected: true, mapping: "standard", axes: [0, -1, 0.5, 0], buttons: { 5: { value: 1 } } }];
  h.look();
  page.pads = [];
  h.look();
  h.look();
  assert.deepEqual(names().filter((n) => n !== "thumb"), ["sticks 0 -1 0.5 0 1", "sticks 0 0 0 0 0"]);
});
