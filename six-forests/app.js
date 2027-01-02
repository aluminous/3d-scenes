// Connects the page to the forest, which lives in web_bg.wasm: loading, the frame loop, and passing things to and fro.
import init, { Forest } from "./pkg/web.js";
import { Controls } from "./controls.js";
import { drawMap } from "./map.js";
import { Sound } from "./sound.js";

const $ = (id) => document.getElementById(id);
const canvas = $("view");
const calm = matchMedia("(prefers-reduced-motion: reduce)").matches;
const phone =
  /Mobi|Android|iPhone|iPad/i.test(navigator.userAgent) ||
  (navigator.maxTouchPoints > 1 && /Mac/.test(navigator.platform));
const testing = new URLSearchParams(location.search).has("test");

const pause = (ms) => new Promise((done) => setTimeout(done, ms));

/** The curtain says why the forest stopped, and nothing may write over that. */
let failed = false;

/** Show what is being done, and let the page draw it. */
function say(text, share) {
  if (!failed) {
    if ($("stage").textContent !== text) $("stage").textContent = text; // a screen reader reads every change aloud
    $("bar").style.width = `${Math.round(share * 100)}%`;
  }
  return pause(0);
}

function fail(text, error) {
  if (error) console.error(error);
  if (failed) return;
  failed = true;
  $("stage").textContent = error ? `${text}: ${error.message ?? error}` : text;
  $("load").className = "bad";
  $("load").hidden = false;
}

function openCurtain() {
  if (!failed) $("load").hidden = true;
}

async function fetched(path) {
  const reply = await fetch(`assets/${path}`);
  if (!reply.ok) throw new Error(`${path}: ${reply.status}`);
  return reply;
}

/** Pictures that have arrived so far, of nine. */
let arrived = 0;
let lastDecoded = Promise.resolve();

/** Unpack a picture when those before it are done: all at once they would fill the memory of a phone. */
function decoded(picture, options) {
  lastDecoded = lastDecoded.then(() => createImageBitmap(picture, options));
  return lastDecoded;
}

/** Hand over the three pictures of an atlas, no larger than the forest will use them. */
async function loadAtlas(forest, name) {
  const options = { colorSpaceConversion: "none", premultiplyAlpha: "none" };
  const width = forest.atlas_width(name);
  if (width) Object.assign(options, { resizeWidth: width, resizeQuality: "high" });
  const pictures = await Promise.all(
    ["c", "n", "m"].map(async (kind) => {
      const picture = await decoded(await (await fetched(`${name}_${kind}.jpg`)).blob(), options);
      arrived++;
      return picture;
    }),
  );
  forest.atlas(name, ...pictures);
  pictures.forEach((picture) => picture.close());
}

/** Work through whatever can be done until the forest stands. */
async function grow(forest) {
  let mapped = forest.has_world(); // then it is the one that is about to go
  let share = 0;
  while (!failed) {
    const stage = forest.grow();
    if (forest.ready()) return;
    if (!mapped && forest.has_world()) {
      drawMap(forest, $("lmap"));
      mapped = true;
    }
    if (stage) await say(stage.label, (share = stage.share));
    else {
      say(`Fetching leaves, bark and soil, ${arrived} of 9`, share);
      await pause(30);
    }
  }
}

function run(forest, controls, sound) {
  let last = performance.now();
  let frames = 0;
  const draw = (passed) => {
    forest.frame(passed);
    const thunder = forest.thunder();
    if (thunder) sound.thunder(thunder[0], thunder[1]);
    if (sound.on) sound.update(forest.sounds());
    if (frames++ % 6 === 0 && forest.ready()) controls.tick();
  };
  const loop = (now) => {
    if (forest.due(now)) {
      const passed = now - last;
      last = now;
      try {
        if (forest.lost()) fail("The graphics driver reset. Reload the page to grow the forest again.");
        else {
          if (forest.ready()) controls.look(now);
          draw(passed);
        }
      } catch (error) {
        fail("The forest stopped", error);
      }
    }
    if (!failed) requestAnimationFrame(loop);
    else if (sound.on) sound.toggle();
  };
  requestAnimationFrame(loop);
}

/** Draw a first picture behind the curtain, where it may take its time, then show the forest. */
async function lift(forest) {
  await say("Opening the gate", 1);
  forest.frame(16);
  while (!forest.drawn()) await pause(16);
  $("load").classList.add("gone");
  setTimeout(() => {
    openCurtain();
    $("load").classList.remove("gone");
  }, 900);
}

async function regrow(forest, controls, seed) {
  $("load").hidden = false;
  forest.plant(seed);
  await grow(forest);
  controls.world();
  openCurtain();
}

/** What a reload should bring back, such as when a new version of the page arrives. */
function remember(forest, controls) {
  const { hour, running, rate, weather, changeable, exposure, mode, x, y, z, yaw, pitch } = forest.status();
  const sky = { hour, running, rate, weather, changeable };
  return { seed: forest.seed(), bright: controls.wantsBright, exposure, ...sky, mode, x, y, z, yaw, pitch };
}

function restore(forest, saved) {
  if (saved.hour === undefined) return;
  forest.set_control("hour", saved.hour);
  forest.set_control("weather", saved.weather + 1); // 0 lets it change by itself, from this one on
  forest.settle();
  if (saved.changeable) forest.set_control("weather", 0);
  forest.set_control("passes", saved.rate);
  if (!saved.running) forest.set_control("passes", 0); // which keeps the rate for whoever lets time run again
  forest.set_control("ev", saved.exposure);
  if (saved.mode !== "tour") forest.resume(saved.mode, saved.x, saved.y, saved.z, saved.yaw, saved.pitch);
}

async function start(saved) {
  if (!isSecureContext) return fail("This forest needs a secure address, one that starts with https.");
  const adapter = await navigator.gpu?.requestAdapter();
  if (!adapter) {
    fail(
      "This forest needs WebGPU, which this browser or device does not offer. Recent versions of Chrome, Edge and Safari do.",
    );
    return;
  }
  const { isFallbackAdapter, architecture, description } = adapter.info;
  const software = isFallbackAdapter || /swiftshader|llvmpipe|software/i.test(`${architecture} ${description}`);
  const [about] = await Promise.all([fetch("scene.json").then((reply) => reply.json()), init()]);
  const forest = await Forest.open(canvas, saved.seed ?? 42, phone, software, calm);
  let controls = null; // until everything is loaded
  window.claude?.hot?.snapshot?.(() => (controls ? remember(forest, controls) : saved));
  const assets = Promise.all([
    ...["leaf", "bark", "ground"].map((name) => loadAtlas(forest, name)),
    fetched("models.json").then(async (reply) => forest.models(await reply.text())),
  ]);
  await Promise.all([assets, grow(forest)]);
  restore(forest, saved);

  const sound = new Sound();
  controls = new Controls(about, forest, sound, (seed) =>
    regrow(forest, controls, seed).catch((error) => fail("The new forest failed to grow", error)),
  );
  controls.brighten(saved.bright ?? false);
  window.forest = forest; // for whoever looks into it from outside
  if (testing) {
    $("load").hidden = true;
    return;
  }
  await lift(forest);
  run(forest, controls, sound);
}

const begin = (saved) => start(saved ?? {}).catch((error) => fail("The forest failed to start", error));
const hot = window.claude?.hot;
if (hot?.ready) hot.ready(begin);
else begin(hot?.data);
