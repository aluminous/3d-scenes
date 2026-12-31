// Page furniture: loading, input and controls. The scene itself is Rust.
import init, { Stage, views } from "./yard.js";
import { Ambience } from "./sound.js";
import { hands } from "./hands.js";
import { panel } from "./panel.js";

const $ = (id) => document.getElementById(id);
const canvas = $("view");
const touchy = matchMedia("(pointer: coarse)").matches;
const calm = matchMedia("(prefers-reduced-motion: reduce)");
const small = touchy && Math.min(screen.width, screen.height) < 820;
const keep = {
  get(k, d) { try { return JSON.parse(localStorage.getItem("yard." + k)) ?? d; } catch { return d; } },
  set(k, v) { try { localStorage.setItem("yard." + k, JSON.stringify(v)); } catch { /* private mode */ } },
};
let stage = null;
let sound = null;
let controls; // the panel, once the yard is there

// ---------------------------------------------------------------- loading

document.head.append(Object.assign(document.createElement("link"), { // from here, so that a slow font holds nothing up
  rel: "stylesheet", href: "https://fonts.googleapis.com/css2?family=Big+Shoulders+Stencil:opsz,wght@10..72,700&family=Barlow:wght@500;600&display=swap",
}));

const turn = new MessageChannel();
/** Let the browser paint and take input; unlike a timer this is quick, also in a hidden tab. */
const breathe = () => new Promise((go) => { turn.port1.onmessage = go; turn.port2.postMessage(0); });

function progress(f, label) {
  if (!$("more").hidden) return; // it has already come to a stop
  const p = Math.round(f * 100);
  $("bar").firstElementChild.style.width = p + "%";
  $("bar").setAttribute("aria-valuenow", p);
  if (label) $("say").textContent = label;
}

function stop(title, text, retry) {
  $("say").textContent = title;
  $("bar").hidden = true;
  $("more").hidden = false;
  $("more").replaceChildren(Object.assign(document.createElement("p"), { textContent: text }));
  if (retry) {
    const b = Object.assign(document.createElement("button"), { textContent: "Try again" });
    b.onclick = () => location.reload();
    $("more").append(b);
  }
  opening.forEach(clearTimeout);
  sound?.toggle(false);
  $("cover").hidden = false;
  $("cover").classList.remove("open");
  document.body.classList.add("loading");
}
let opening = []; // timers that clear the cover away

// Every viewpoint has a link of its own, such as #harbour.
let names = [];
const slug = (name) => name.toLowerCase().replace(/[^a-z0-9]+/g, "-");
const linked = () => names.findIndex((n) => slug(n) === location.hash.slice(1));
const cards = {
  "the-wall": ["wall.jpg", "Red, yellow, blue and green containers stacked six high over a lily pond, ivy falling down the columns"],
  "courtyard": ["court.jpg", "A courtyard of potted plants under string lights at night"],
  "harbour": ["harbour.jpg", "Dusk at the shore: a palm and a rusting gantry crane, lit towers in the haze across the water"],
  "alley": ["alley.jpg", $("still").alt],
};
const show = ([src, alt]) => {
  $("still").previousElementSibling?.remove(); // only the first picture has an upright version
  Object.assign($("still"), { src, alt });
};
if (/^#(the-wall|harbour)$/.test(location.hash)) show(cards[location.hash.slice(1)]);

// Without WebGPU the visitor still gets to see the place.
function postcards() {
  let k = 0;
  if (!calm.matches) setInterval(() => show(Object.values(cards)[k++ % 4]), 6000);
}

// Fetch the program and count its bytes for the bar on the side: given the
// response itself, the browser can keep the compiled code for the next visit.
async function program(url) {
  const r = await fetch(url);
  if (!r.ok) throw new Error("could not load " + url);
  const total = Number(r.headers.get("content-length")) || SIZE;
  (async (bytes) => {
    let got = 0;
    for (let part; !(part = await bytes.read()).done;) progress(Math.min((got += part.value.byteLength) / total, 1) * 0.2, "Opening the gate");
  })(r.clone().body.getReader()).catch(() => {});
  return r;
}
const SIZE = 940000; // rough size of the program, for hosts that send no length

function pixels() {
  // a resolution that somebody chose is a share of what the screen really has
  const cap = keep.get("resolution", 0) ? Infinity : small ? 1.15e6 : 3.7e6;
  const w = innerWidth, h = innerHeight;
  const k = Math.min(devicePixelRatio || 1, Math.sqrt(cap / Math.max(w * h, 1)));
  return [Math.max(16, Math.round(w * k)), Math.max(16, Math.round(h * k))];
}

let shown; // the scene.json
let was; // the visitor's place, handed over when a new version of the page loads, or another yard is grown
let card = ""; // the browser's words for the graphics card
/** Grows a yard for this detail, with the visitor at that viewpoint. */
async function grow(quality, view) {
  stage = await Stage.create(canvas, quality, card, small, view, (f, s) => { progress(0.2 + 0.8 * f, s); return breathe(); });
  stage.set_calm(calm.matches);
}
/** Puts the visitor back, and opens the curtain. */
function enter() {
  if (was?.rain) face.set_control("rain", 1);
  if (was?.clock) face.set_control("passes", 1);
  if (was?.pose) stage.stand(...was.pose, was.hour, was.own === true); // last, as it settles the weather
  refresh();
  $("cover").classList.add("open");
  opening = [
    setTimeout(() => document.body.classList.remove("loading"), 550), // once the title has gone
    setTimeout(() => $("cover").hidden = true, 1500),
  ];
  requestAnimationFrame(loop);
}
async function boot() {
  if (!navigator.gpu) {
    postcards();
    return stop("This browser cannot draw the live yard", "The scene needs WebGPU. A current Chrome, Edge or Safari has it; on a phone, opening this page in the browser itself often helps.");
  }
  try {
    const about = fetch("scene.json").then((r) => r.json());
    about.catch(() => {}); // as below
    const ready = init({ module_or_path: program("yard_bg.wasm") });
    ready.catch(() => {}); // reported below, if it gets that far
    const adapter = await navigator.gpu.requestAdapter({ powerPreference: "high-performance" });
    if (!adapter) throw new Error("no adapter");
    card = [adapter.info?.vendor, adapter.info?.architecture].filter(Boolean).join(" ");
    await ready;
    [canvas.width, canvas.height] = pixels();
    names = views();
    shown = await about;
    await grow(keep.get("quality", 3), linked());
  } catch (e) {
    console.error(e);
    postcards();
    const none = /no (suitable graphics )?adapter/i.test(String(e));
    return stop(
      none ? "No graphics card answered" : "The yard would not open",
      none ? "WebGPU is here, but the browser could not reach a graphics card. Hardware acceleration may be switched off in its settings." : "Something went wrong while building the scene. " + String(e?.message ?? e).slice(0, 160),
      true,
    );
  }
  calm.addEventListener("change", () => stage?.set_calm(calm.matches));
  const upright = () => canvas.width <= canvas.height, before = upright();
  fit(); // the window may have changed meanwhile, and with its shape the first view
  if (upright() !== before) stage.place(stage.view());
  furnish();
  enter();
  if (document.hasFocus()) canvas.focus({ preventScroll: true });
}

const place = () => ({ pose: [...stage.pose()].slice(0, 5), hour: stage.hour(), own: stage.own_time(), clock: !!stage.control("passes"), rain: !!stage.control("rain") });

/** A yard grown for the lowest detail lacks the finest plants. Whoever asks for more gets another one, and goes on where they were. */
async function regrow() {
  const quality = stage.control("quality"), held = stage.paused(), old = stage;
  was = place();
  stage = null; // hands and controls wait
  const left = old.close();
  opening.forEach(clearTimeout);
  progress(0.2, "Growing the finest leaves");
  $("cover").hidden = false;
  document.body.classList.add("loading");
  await breathe(); // or it would not fade in
  $("cover").classList.remove("open");
  try { await grow(quality, -1); } catch (e) {
    console.error(e);
    return stop("The yard would not open again", "Something went wrong while growing it for more detail. " + String(e?.message ?? e).slice(0, 160), true);
  }
  fit(); // the window may have changed meanwhile
  controls.restore(KNOWN);
  hand.size();
  stage.set_pause(held);
  enter();
  stage.go_on(left); // also as wide as they saw it
}

// ---------------------------------------------------------------- frames

let beat = 0;
let resized = 0;

function loop(t) {
  if (stage.thin()) return regrow();
  const ms = Math.min(stage.due(t), 200);
  if (!ms) return requestAnimationFrame(loop); // the screen shows more pictures than are asked for
  if (resized && t - resized > 120) { resized = 0; fit(); } // once the window rests; a new size empties the canvas, so draw right after
  hand.look();
  let ok = false;
  try { ok = stage.frame(ms); } catch (e) { console.error(e); }
  if (!ok) return stop("The picture was interrupted", "The graphics card was reset or taken by another program.", true);
  const hit = stage.tapped();
  if (hit === 1) sound?.door();
  if (hit === 2) sound?.rustle();
  controls.look(t);
  if ((beat = (beat + 1) % 15) === 0) refresh();
  requestAnimationFrame(loop);
}

/** What the scene does not tell the controls by itself. */
function refresh() {
  sound?.update(stage.air());
  const [ms, w, h, triangles] = stage.info();
  controls.info("speed", `${(1000 / ms).toFixed(0)} frames a second at ${w} × ${h}, ${(triangles / 1e6).toFixed(1)} million triangles`);
}
function fit() {
  const [w, h] = pixels();
  if (canvas.width === w && canvas.height === h) return;
  Object.assign(canvas, { width: w, height: h });
  stage.resize(w, h);
}
addEventListener("resize", () => { resized = performance.now(); });
document.addEventListener("visibilitychange", () => { stage?.rest(); if (sound?.on) document.hidden ? sound.c.suspend() : sound.c.resume(); });

// ---------------------------------------------------------------- hands

// What fingers, mouse, keys and game controllers mean is the same for every scene. Here is what else keys do.
const hand = hands({
  canvas,
  scene: () => stage,
  stick: $("stick"),
  used: () => controls?.quiet(1600),
  tap: () => controls?.tapped(),
  digit: (n) => { if (n <= names.length) face.set_control("view", n - 1); },
  keys: {
    Space: () => pause(!stage.paused()),
    KeyH: () => controls.toggle(),
    KeyR: () => flip("rain"),
    KeyM: () => flip("sound"),
    KeyT: () => flip("tour"),
    KeyF: () => controls.fill(),
  },
});
function pause(on) {
  stage.set_pause(on);
  if (on) controls.say("Everything stands still. Space lets it go on.", 9000);
  else controls.quiet();
}

addEventListener("keydown", (e) => {
  if (e.key === "Tab") document.body.classList.add("tabbing"); // show where the focus is, also on the picture
});
addEventListener("pointerdown", () => document.body.classList.remove("tabbing"));
// After a mouse has used a control the keys go back to walking, or Space would press it again.
addEventListener("click", (e) => {
  if (stage && e.pointerType !== "touch" && (e.detail && e.target.closest?.("button") || e.target.type === "range")) canvas.focus({ preventScroll: true });
});

// ---------------------------------------------------------------- controls

/** The yard as the controls see it: with sound, which is the page's own, and links to the viewpoints. */
const face = {
  control: (id) => (id === "sound" ? Number(sound?.on ?? false) : stage.control(id)),
  set_control(id, value) {
    if (id === "sound") return listen(value > 0.5);
    stage.set_control(id, value);
    if (id !== "view") return;
    try { history.replaceState(null, "", "#" + slug(names[value])); } catch { /* some frames forbid it */ }
  },
  act() {},
  news: () => stage.news(),
};
const flip = (id) => face.set_control(id, face.control(id) ? 0 : 1);

function listen(on) {
  if (on === (sound?.on ?? false)) return;
  try { sound ??= new Ambience(); } catch { return controls.say("Sound is not available here", 6000); }
  sound.toggle(on);
  sound.update(stage.air());
}
addEventListener("hashchange", () => { const i = stage ? linked() : -1; if (i >= 0) face.set_control("view", i); });

const KNOWN = ["view", "sound"]; // what a new yard does not have to be told
function furnish() {
  controls = panel({
    title: null, // the only one is on the way in
    about: shown, scene: () => stage && face, canvas, keep,
    changed(id) { if (id === "resolution") resized = 1; }, // what somebody chose is a share of what the screen really has
  });
  controls.restore(KNOWN);
  hand.size();
  hand.lift(controls.up, controls.down);
  controls.help(touchy ? "Left thumb walks, right thumb looks. Tap doors and leaves."
    : "Drag to look, W A S D to walk, E and Q to rise and sink. Click doors and leaves. H hides the controls.");
}

// Keep the visitor where they stand when the page is updated under them.
const hot = window.claude?.hot;
hot?.snapshot?.(() => stage ? place() : was ?? {});
if (hot?.ready) hot.ready((d) => { was = d; boot(); }); else { was = hot?.data; boot(); }
// for tests
window.yard = () => stage;
