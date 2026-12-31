// What the page adds to the controls that all scenes have in common (../../../../../controls/web): the map, the seed, the
// sound, and light brighter than white.
import { hands } from "./hands.js";
import { drawMap, drawWalker, offMap } from "./map.js";
import { panel } from "./panel.js";

const $ = (id) => document.getElementById(id);
const brightScreen = matchMedia("(dynamic-range: high)");
const touch = matchMedia("(pointer: coarse)").matches;
const TOUR = 0;
const NEXT_MODE = [1, 2, TOUR];
const WELCOME = touch
  ? "You are on a tour. Drag to look around, or push in the lower left to walk. Tap the picture to see it without the controls."
  : "You are on a tour. Drag to look around, W A S D to walk, E and Q for height, T for the tour again. Click the picture, or press H, to see it without the controls.";
const ON_FOOT = touch
  ? "Push in the lower left to walk, drag to look, spread two fingers to zoom."
  : "W A S D to walk, Shift to run, E and Q for height, drag or \u2190 \u2192 to look, scroll to zoom.";

/** For the next visit, where that is allowed. */
const keep = {
  get(k, other) {
    try {
      return JSON.parse(localStorage.getItem(`six-forests.${k}`)) ?? other;
    } catch {
      return other;
    }
  },
  set(k, v) {
    try {
      localStorage.setItem(`six-forests.${k}`, JSON.stringify(v));
    } catch {
      // a private window
    }
  },
};

/** A typed seed: up to nine digits as they are, anything else boiled down to a number. */
function seedFrom(text) {
  if (/^\d{1,9}$/.test(text)) return Number(text);
  return [...text].reduce((sum, letter) => (sum * 31 + letter.charCodeAt(0)) >>> 0, 7);
}

export class Controls {
  #forest;
  #sound;
  #regrow;
  #panel;
  #hands;
  #land = document.createElement("canvas");
  #wantsBright = false;
  #toured = true;
  #told = false;
  /** Since when frames are counted, and how many. */
  #speed = { from: 0, frames: 0 };

  /** `about`: the scene.json. `regrow(seed)`: plants another land. */
  constructor(about, forest, sound, regrow) {
    this.#forest = forest;
    this.#sound = sound;
    this.#regrow = regrow;
    const map = $("map");
    map.hidden = false;
    const canvas = $("view");
    // the forest as the controls see it, with what is the page's own
    const face = {
      control: (id) => (id === "sound" ? +sound.on : id === "bright" ? this.#shownBright() : forest.control(id)),
      set_control: (id, value) => {
        if (id === "sound") value > 0 !== sound.on && sound.toggle();
        else if (id === "bright") this.brighten(value > 0);
        else forest.set_control(id, value);
      },
      act: (id, luck) => forest.act(id, luck),
      news: () => forest.news(),
    };
    this.#panel = panel({ about, scene: () => forest.ready() && face, canvas, keep, own: { map } });
    // only what is kept from one visit to the next; the forest knows the rest
    this.#panel.restore(["forest", "mode", "passes", "weather", "still", "sound", "focal", "aperture", "ev", "bright"]);
    const other = (id) => () => forest.set_control(id, +!forest.control(id));
    this.#hands = hands({
      canvas,
      scene: () => forest.ready() && forest,
      stick: $("stick"),
      keys: {
        Space: other("still"),
        KeyT: () => forest.set_control("mode", TOUR),
        KeyC: () => forest.set_control("mode", NEXT_MODE[forest.control("mode")]),
        KeyP: () => {
          const { running, rate } = forest.status();
          forest.set_control("passes", running ? 0 : rate);
        },
        KeyM: () => sound.toggle(),
        KeyH: () => this.#panel.toggle(),
        KeyF: () => this.#panel.fill(),
      },
      digit: (n) => n <= 6 && forest.set_control("forest", n),
      used: () => this.#panel.quiet(4000),
      tap: (e) => (this.#panel.aside ? this.#focus(e) : this.#panel.tapped()),
    });
    this.#hands.size();
    this.#hands.lift(this.#panel.up, this.#panel.down);
    brightScreen.addEventListener("change", () => this.brighten()); // the window is on another screen, perhaps
    $("mapc").addEventListener("click", (e) => {
      const box = $("mapc").getBoundingClientRect();
      forest.jump(...offMap((e.clientX - box.left) / box.width, (e.clientY - box.top) / box.height));
    });
    this.#wireSeed();
    this.world();
    this.#panel.help(WELCOME);
  }

  /** Whether the brightest things are shown brighter than white. Nothing where that is not to be had. */
  #shownBright() {
    return brightScreen.matches && this.#forest.can_be_bright() ? +this.#forest.bright() : undefined;
  }

  /** Shows the brightest things brighter than white, or not; never on a screen that would only cut them off. */
  brighten(on = this.#wantsBright) {
    this.#wantsBright = on;
    const can = brightScreen.matches && this.#forest.can_be_bright();
    if (this.#forest.bright() !== (on && can)) this.#forest.set_bright(on && can);
  }

  /** Whether they are to be brighter than white wherever the screen can do it. */
  get wantsBright() {
    return this.#wantsBright;
  }

  #wireSeed() {
    const plant = async (seed) => {
      $("dice").disabled = $("grow").disabled = true;
      await this.#regrow(seed);
      $("dice").disabled = $("grow").disabled = false;
    };
    $("seedf").addEventListener("submit", (e) => {
      e.preventDefault();
      plant(seedFrom($("seed").value.trim()));
    });
    $("dice").onclick = () => plant(Math.floor(Math.random() * 99999));
  }

  /** A new world: draw its map once and keep it. */
  world() {
    const map = $("mapc");
    this.#land.width = this.#land.height = map.width;
    drawMap(this.#forest, this.#land);
    $("seed").value = this.#forest.seed();
    $("count").textContent = `${this.#forest.tree_count().toLocaleString("en")} trees`;
  }

  /** Before every frame. */
  look(now) {
    this.#hands.look();
    this.#panel.look(now);
    this.#speed.frames++;
    if (now - this.#speed.from < 1000) return;
    const { width, height } = $("view");
    const rate = Math.round((this.#speed.frames * 1000) / (now - this.#speed.from));
    const { detail } = this.#forest.status();
    this.#panel.info("speed", `${rate} frames a second, ${detail} detail, ${width}\u00a0×\u00a0${height}\u00a0pixels`);
    this.#speed = { from: now, frames: 0 };
  }

  /** What changes by itself; called a few times a second. */
  tick() {
    const s = this.#forest.status();
    const touring = s.mode === "tour";
    if (this.#toured && !touring && !this.#told) {
      this.#told = true;
      this.#panel.help(ON_FOOT);
    }
    this.#toured = touring;
    const where = s.place + (s.freezing ? ". Cold enough here for the rain to fall as snow" : "");
    if ($("where").textContent !== where) $("where").textContent = where;
    this.#panel.info("focus", `${s.held ? "Held" : "Auto"}, ${s.focus.toFixed(s.focus < 10 ? 1 : 0)}\u00a0m`);
    if ($("mapc").offsetParent) {
      const g = $("mapc").getContext("2d");
      g.drawImage(this.#land, 0, 0);
      drawWalker(g, this.#land.width, s);
    }
  }

  /** Focuses on what is there in the picture, and marks it for a moment. On tour that is the director's business. */
  #focus({ clientX, clientY }) {
    if (!this.#forest.focus_at((clientX / innerWidth) * 2 - 1, 1 - (clientY / innerHeight) * 2)) return;
    const mark = $("reticle");
    mark.style.left = `${clientX}px`;
    mark.style.top = `${clientY}px`;
    mark.hidden = false;
    clearTimeout(this.fading);
    this.fading = setTimeout(() => (mark.hidden = true), 900);
  }
}
