// What a page keeps for the next visit, with a pretend store.
import { test } from "node:test";
import assert from "node:assert/strict";
import { keeper } from "../web/panel.js";

test("each page has choices of its own", () => {
  const all = new Map();
  globalThis.localStorage = { getItem: (k) => all.get(k) ?? null, setItem: (k, v) => all.set(k, v) };
  const [hill, yard] = [keeper("hill."), keeper("yard.")];
  assert.equal(hill.get("rate", 60), 60);
  hill.set("rate", 0);
  assert.equal(hill.get("rate", 60), 0);
  assert.equal(yard.get("rate", 60), 60);
  assert.deepEqual([...all], [["hill.rate", "0"]]);
  all.set("yard.rate", "no JSON");
  assert.equal(yard.get("rate", 60), 60);
});
test("a browser that forbids it is no reason to stop", () => {
  globalThis.localStorage = { getItem() { throw new Error("no"); }, setItem() { throw new Error("no"); } };
  keeper("hill.").set("rate", 0);
  assert.equal(keeper("hill.").get("rate", 60), 60);
});
