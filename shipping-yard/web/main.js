// Page furniture: loading, input and controls. The scene itself is Rust.
import init, { Stage, views } from "./yard.js";
import { Ambience } from "./sound.js";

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
  const cap = small ? 1.15e6 : 3.7e6;
  const w = innerWidth, h = innerHeight;
  const k = Math.min(devicePixelRatio || 1, Math.sqrt(cap / Math.max(w * h, 1)));
  return [Math.max(16, Math.round(w * k)), Math.max(16, Math.round(h * k))];
}

let was; // the visitor's place, handed over when a new version of the page loads
async function boot() {
  if (!navigator.gpu) {
    postcards();
    return stop("This browser cannot draw the live yard", "The scene needs WebGPU. A current Chrome, Edge or Safari has it; on a phone, opening this page in the browser itself often helps.");
  }
  try {
    const ready = init({ module_or_path: program("yard_bg.wasm") });
    ready.catch(() => {}); // reported below, if it gets that far
    const adapter = await navigator.gpu.requestAdapter({ powerPreference: "high-performance" });
    if (!adapter) throw new Error("no adapter");
    const card = [adapter.info?.vendor, adapter.info?.architecture].filter(Boolean).join(" ");
    await ready;
    [canvas.width, canvas.height] = pixels();
    names = views();
    stage = await Stage.create(canvas, keep.get("detail", 3), card, small, linked(), (f, s) => { progress(0.2 + 0.8 * f, s); return breathe(); });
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
  stage.set_calm(calm.matches);
  calm.addEventListener("change", () => stage.set_calm(calm.matches));
  const upright = () => canvas.width <= canvas.height, before = upright();
  fit(); // the window may have changed meanwhile, and with its shape the first view
  if (upright() !== before) stage.place(stage.view());
  controls();
  if (was?.rain) $("rain").click();
  if (was?.clock) $("clock").click();
  if (was?.pose) stage.stand(...was.pose, was.hour, was.own === true); // last, as it settles the weather
  refresh();
  $("cover").classList.add("open");
  opening = [
    setTimeout(() => document.body.classList.remove("loading"), 550), // once the title has gone
    setTimeout(() => $("cover").hidden = true, 1500),
  ];
  if (document.hasFocus()) canvas.focus({ preventScroll: true });
  requestAnimationFrame(loop);
}

// ---------------------------------------------------------------- frames

const keys = new Set();
const stick = { x: 0, y: 0 };
let lift = 0;
let last = 0;
let beat = 0;
let resized = 0;

function loop(t) {
  if (touchy && last && t - last < 10.5) return requestAnimationFrame(loop); // sixty a second are enough for a battery
  const ms = last ? Math.min(t - last, 200) : 16;
  last = t;
  if (resized && t - resized > 120) { resized = 0; fit(); } // once the window rests; a new size empties the canvas, so draw right after
  const on = (...k) => k.some((c) => keys.has(c)) ? 1 : 0;
  const x = on("KeyD", "ArrowRight") - on("KeyA", "ArrowLeft") + stick.x;
  const y = on("KeyW", "ArrowUp") - on("KeyS", "ArrowDown") + stick.y;
  stage.walk(x, y, on("Space", "KeyE") - on("KeyC", "KeyQ") + lift, on("ShiftLeft", "ShiftRight") === 1 || Math.hypot(stick.x, stick.y) > 0.97);
  let ok = false;
  try { ok = stage.frame(ms); } catch (e) { console.error(e); }
  if (!ok) return stop("The picture was interrupted", "The graphics card was reset or taken by another program.", true);
  if ((beat = (beat + 1) % 15) === 0) refresh();
  requestAnimationFrame(loop);
}

const clockText = (h) => {
  const m = Math.round((h % 24) * 12) * 5 % 1440;
  return new Date(2000, 0, 1, Math.floor(m / 60), m % 60).toLocaleTimeString([], { hour: "numeric", minute: "2-digit" });
};
function refresh() {
  const h = stage.hour();
  if (document.activeElement !== $("hour") || !$("hour").matches(":active")) $("hour").value = h;
  const s = clockText(h);
  if ($("now").value !== s) { $("now").value = s; $("hour").setAttribute("aria-valuetext", s); }
  mark(stage.view());
  $("tour").setAttribute("aria-pressed", stage.touring());
  sound?.update(stage.air());
  if (!$("panel").hidden) {
    const [ms, w, h, triangles] = stage.info();
    $("stats").textContent = `${(1000 / ms).toFixed(0)} frames a second at ${w} × ${h}, ${(triangles / 1e6).toFixed(1)} million triangles`;
  }
}
function fit() {
  const [w, h] = pixels();
  if (canvas.width === w && canvas.height === h) return;
  Object.assign(canvas, { width: w, height: h });
  stage.resize(w, h);
}
addEventListener("resize", () => { resized = performance.now(); });
document.addEventListener("visibilitychange", () => { last = 0; if (document.hidden) { keys.clear(); if (sound?.on) sound.c.suspend(); } else if (sound?.on) sound.c.resume(); });

// ---------------------------------------------------------------- hands

const fingers = new Map();
let pinch = 0;
let lastTap = { t: 0, x: 0, y: 0 };
const ndc = (e) => [e.clientX / innerWidth * 2 - 1, 1 - e.clientY / innerHeight * 2];
const perPixel = () => 1.15 / Math.min(innerHeight, innerWidth * 1.2);

canvas.addEventListener("pointerdown", (e) => {
  if (!stage || e.button > 0) return;
  canvas.setPointerCapture(e.pointerId);
  canvas.focus({ preventScroll: true });
  const down = [...fingers.values()];
  const both = down.find((f) => f.far < 6 && e.timeStamp - f.t0 < 150); // two fingers at once are a pinch
  if (both) both.walk = false;
  const walk = !both && !down.some((f) => f.walk) && e.pointerType === "touch" && e.clientX < innerWidth * 0.42 && e.clientY > innerHeight * 0.3;
  fingers.set(e.pointerId, { walk, x0: e.clientX, y0: e.clientY, x: e.clientX, y: e.clientY, t0: e.timeStamp, t: e.timeStamp, vx: 0, vy: 0, far: 0 });
  if (!walk) canvas.classList.add("held");
  pinch = 0;
});
canvas.addEventListener("pointermove", (e) => {
  const f = fingers.get(e.pointerId);
  if (!f) return;
  const dx = e.clientX - f.x, dy = e.clientY - f.y, dt = Math.max(e.timeStamp - f.t, 1);
  f.far = Math.max(f.far, Math.hypot(e.clientX - f.x0, e.clientY - f.y0));
  Object.assign(f, { x: e.clientX, y: e.clientY, t: e.timeStamp });
  const free = [...fingers.values()].filter((g) => !g.walk);
  if (free.length === 2) {
    const d = Math.hypot(free[0].x - free[1].x, free[0].y - free[1].y);
    if (pinch) stage.zoom(pinch / d);
    pinch = d;
    f.vx = f.vy = 0;
    return;
  }
  if (f.walk) {
    if (f.far < 6) return;
    const px = f.x - f.x0, py = f.y - f.y0, l = Math.hypot(px, py), r = Math.min(l, 52);
    stick.x = px / Math.max(l, 1) * r / 52;
    stick.y = -py / Math.max(l, 1) * r / 52;
    const s = $("stick");
    s.hidden = false;
    s.style.left = f.x0 + "px"; s.style.top = f.y0 + "px";
    s.firstElementChild.style.transform = `translate(${px / Math.max(l, 1) * r}px, ${py / Math.max(l, 1) * r}px)`;
    seen();
    return;
  }
  if (f.far < 4) return;
  const k = perPixel() * (e.pointerType === "touch" ? 1.5 : 1);
  f.vx = f.vx * 0.6 + dx / dt * 0.4; f.vy = f.vy * 0.6 + dy / dt * 0.4;
  stage.look(-dx * k, dy * k);
  seen();
});
function drop(e) {
  const f = fingers.get(e.pointerId);
  if (!f) return;
  fingers.delete(e.pointerId);
  pinch = 0;
  canvas.classList.remove("held");
  if (f.walk) { stick.x = stick.y = 0; $("stick").hidden = true; }
  if (e.type === "pointercancel") return;
  if (f.far < 7 && e.timeStamp - f.t0 < 450) {
    const twice = e.timeStamp - lastTap.t < 380 && Math.hypot(e.clientX - lastTap.x, e.clientY - lastTap.y) < 30;
    lastTap = { t: twice ? 0 : e.timeStamp, x: e.clientX, y: e.clientY };
    const hit = stage.tap(...ndc(e), twice);
    if (hit === 1) sound?.door();
    if (hit === 2) sound?.rustle();
    if (hit) seen();
  } else if (!f.walk && e.timeStamp - f.t < 60) {
    const k = perPixel() * 1000 * (e.pointerType === "touch" ? 1.5 : 1);
    stage.release(-f.vx * k, f.vy * k);
  }
}
canvas.addEventListener("pointerup", drop);
canvas.addEventListener("pointercancel", drop);
canvas.addEventListener("wheel", (e) => { e.preventDefault(); stage?.zoom(Math.exp(Math.sign(e.deltaY) * Math.min(Math.abs(e.deltaY), 120) * 0.0012)); }, { passive: false });
canvas.addEventListener("contextmenu", (e) => e.preventDefault());

addEventListener("keydown", (e) => {
  if (e.key === "Tab") document.body.classList.add("tabbing"); // show where the focus is, also on the picture
  if (!stage || e.ctrlKey || e.metaKey || e.altKey) return;
  const field = e.target instanceof HTMLInputElement, button = e.target instanceof HTMLButtonElement;
  if (e.key === "Escape") { panel(false); return; }
  if (field && e.code.startsWith("Arrow")) return;
  if (button && (e.code === "Space" || e.code === "Enter")) return;
  if (e.code.startsWith("Arrow") || e.code === "Space") e.preventDefault();
  keys.add(e.code);
  if (e.repeat) return;
  const n = Number(e.key);
  if (n >= 1 && n <= names.length) go(n - 1);
  else if (e.code === "KeyH") ui(document.body.classList.contains("quiet"));
  else if (e.code === "KeyR") $("rain").click();
  else if (e.code === "KeyM") $("sound").click();
  else if (e.code === "KeyT") $("tour").click();
  else if (e.code === "KeyF") $("full").click();
  if (/^(Key[WASD]|Arrow)/.test(e.code)) seen();
});
addEventListener("keyup", (e) => { if (e.key === "Meta") keys.clear(); else keys.delete(e.code); }); // macOS swallows the others' release
addEventListener("blur", () => keys.clear());
addEventListener("pointerdown", () => document.body.classList.remove("tabbing"));
// After a mouse has used a control the keys go back to walking, or Space would press it again.
addEventListener("click", (e) => {
  if (stage && e.pointerType !== "touch" && (e.detail && e.target.closest?.("button") || e.target.type === "range")) canvas.focus({ preventScroll: true });
});

// ---------------------------------------------------------------- controls

let hinted = false;
function hint(s, ms = 9000) {
  const h = $("hint");
  h.textContent = s;
  h.classList.remove("gone");
  clearTimeout(hint.t);
  hint.t = setTimeout(() => h.classList.add("gone"), ms);
}
function seen() {
  if (!hinted) { hinted = true; clearTimeout(hint.t); hint.t = setTimeout(() => $("hint").classList.add("gone"), 1600); }
}
function mark(i) {
  for (const b of $("spots").querySelectorAll("[data-i]")) {
    const on = Number(b.dataset.i) === i;
    if ((b.getAttribute("aria-pressed") === "true") === on) continue;
    b.setAttribute("aria-pressed", on);
    if (on) b.scrollIntoView({ behavior: calm.matches ? "auto" : "smooth", block: "nearest", inline: "center" });
  }
}
function go(i) {
  stage.set_tour(false);
  stage.go(i);
  mark(i);
  seen();
  try { history.replaceState(null, "", "#" + slug(names[i])); } catch { /* some frames forbid it */ }
}
addEventListener("hashchange", () => { const i = stage ? linked() : -1; if (i >= 0) go(i); });
function ui(on) {
  const inside = document.activeElement?.closest(".ui, #show");
  document.body.classList.toggle("quiet", !on);
  $("show").hidden = on;
  if (!on) panel(false);
  if (inside) $(on ? "hide" : "show").focus();
}
function panel(on) {
  if (on && $("panel").hidden) refresh();
  if (!on && $("panel").contains(document.activeElement)) $("gear").focus();
  $("panel").hidden = !on;
  $("gear").setAttribute("aria-expanded", on);
}
const flip = (b) => { const on = b.getAttribute("aria-pressed") !== "true"; b.setAttribute("aria-pressed", on); return on; };

function controls() {
  const tour = Object.assign(document.createElement("button"), { id: "tour", textContent: "Tour" });
  tour.setAttribute("aria-pressed", false);
  tour.onclick = () => stage.set_tour(flip(tour));
  $("spots").append(tour, ...names.map((name, i) => {
    const b = Object.assign(document.createElement("button"), { textContent: name });
    b.dataset.i = i;
    b.setAttribute("aria-pressed", false);
    b.onclick = () => go(i);
    return b;
  }));
  $("hour").oninput = (e) => { stage.set_hour(Number(e.target.value)); refresh(); };
  $("clock").onclick = () => stage.set_clock(flip($("clock")));
  $("rain").onclick = () => stage.set_rain(flip($("rain")));
  $("sound").onclick = () => {
    try { sound ??= new Ambience(); } catch { return hint("Sound is not available here"); }
    sound.toggle(flip($("sound")));
    sound.update(stage.air());
  };
  $("gear").onclick = () => panel($("panel").hidden);
  $("hide").onclick = () => ui(false);
  $("show").onclick = () => ui(true);
  $("wind").value = keep.get("wind", 0.55);
  $("wind").oninput = (e) => { stage.set_wind(Number(e.target.value)); keep.set("wind", Number(e.target.value)); };
  stage.set_wind(Number($("wind").value));
  const seg = [...document.querySelectorAll("[data-q]")];
  const press = (q) => seg.forEach((b) => b.setAttribute("aria-pressed", Number(b.dataset.q) === q));
  press(keep.get("detail", 3));
  for (const b of seg) b.onclick = () => { const q = Number(b.dataset.q); press(q); keep.set("detail", q); stage.set_quality(q); };
  const root = document.documentElement;
  if (root.requestFullscreen) $("full").onclick = () => (document.fullscreenElement ? document.exitFullscreen() : root.requestFullscreen()).catch(() => hint("Full screen is not available here"));
  else $("full").hidden = true;
  $("lift").hidden = !touchy;
  for (const [id, v] of [["up", 1], ["down", -1]]) {
    const b = $(id);
    b.onpointerdown = (e) => { lift = v; b.setPointerCapture(e.pointerId); };
    b.onpointerup = b.onpointercancel = b.onlostpointercapture = () => { lift = 0; };
    b.onclick = (e) => { if (!e.detail) { lift = v; setTimeout(() => { lift = 0; }, 500); } }; // from a keyboard or a screen reader
    b.oncontextmenu = (e) => e.preventDefault();
  }
  hint(touchy ? "Left thumb walks, right thumb looks. Tap doors and leaves." : "Drag to look, W A S D to walk. Click doors and leaves.");
  refresh();
}

// Keep the visitor where they stand when the page is updated under them.
const hot = window.claude?.hot;
hot?.snapshot?.(() => stage ? { pose: [...stage.pose()].slice(0, 5), hour: stage.hour(), own: stage.own_time(), clock: $("clock").getAttribute("aria-pressed") === "true", rain: $("rain").getAttribute("aria-pressed") === "true" } : was ?? {});
if (hot?.ready) hot.ready((d) => { was = d; boot(); }); else { was = hot?.data; boot(); }
// for tests
window.yard = () => stage;
