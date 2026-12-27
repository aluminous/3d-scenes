// The painted trail sign: time, weather, camera, map and lens.
import { drawMap, drawWalker, offMap } from "./map.js";

const $ = (id) => document.getElementById(id);
const narrow = () => innerWidth < 900;
const brightScreen = matchMedia("(dynamic-range: high)");
const touch = () => matchMedia("(pointer: coarse)").matches;
const HINTS = {
  fly: "W A S D to fly, E and Q for height, Shift for speed, drag or \u2190 \u2192 to look, scroll to zoom, click to focus, T for the tour",
  walk: "W A S D to walk, Shift to run, E to fly, drag or \u2190 \u2192 to look, scroll to zoom, click to focus, T for the tour",
};
const NEXT_MODE = { tour: "walk", walk: "fly", fly: "tour" };

/** Shows what a slider stands for, to the eye and to a screen reader. */
function explain(slider, shown, text) {
  $(shown).textContent = text;
  $(slider).setAttribute("aria-valuetext", text);
}

/** Marks the buttons of a row that stand for what is so now. */
function press(id, ...keys) {
  for (const button of $(id).children) button.setAttribute("aria-pressed", keys.includes(button.dataset.key));
}

/** A slider from 0 to 100 that moves evenly in stops, from `least` to `most`. */
const stops = (least, most) => ({
  value: (slider) => least * (most / least) ** (slider / 100),
  slider: (value) => (Math.log(value / least) / Math.log(most / least)) * 100,
});
const FOCAL = stops(14, 135);
const APERTURE = stops(1.4, 16);

function clock(hour) {
  const minutes = Math.floor(hour * 60) % 1440;
  return `${String(Math.floor(minutes / 60)).padStart(2, "0")}:${String(minutes % 60).padStart(2, "0")}`;
}

/** A typed seed: up to nine digits as they are, anything else boiled down to a number. */
function seedFrom(text) {
  if (/^\d{1,9}$/.test(text)) return Number(text);
  return [...text].reduce((sum, letter) => (sum * 31 + letter.charCodeAt(0)) >>> 0, 7);
}

export class Controls {
  #forest;
  #sound;
  #regrow;
  #land = document.createElement("canvas");
  #wantsBright = false;
  /** The camera mode that the buttons show. */
  #mode = "";

  constructor(forest, sound, regrow) {
    this.#forest = forest;
    this.#sound = sound;
    this.#regrow = regrow;
    this.#buildRows();
    this.#wireTime();
    this.#wireLens();
    this.#wirePanels();
    this.#wireSeed();
    this.#wireStick();
    this.#wireKeys();
    this.world();
    this.sync();
  }

  /** Does something to the forest, then shows the outcome. */
  #act = (change) => (event) => {
    change(event);
    this.sync();
  };

  #row(id, items, choose) {
    const row = $(id);
    row.replaceChildren(
      ...items.map(([key, name]) => {
        const button = document.createElement("button");
        button.id = `${id}-${key}`;
        button.dataset.key = key;
        button.textContent = name;
        return button;
      }),
    );
    row.addEventListener("click", (e) => {
      const button = e.target.closest("button");
      if (button) this.#act(() => choose(button.dataset.key))();
    });
  }

  #buildRows() {
    const forest = this.#forest;
    const numbered = (names) => names.map((name, i) => [i, name]);
    this.#row("weather", [...numbered(forest.weather_names()), ["auto", "Changeable"]], (key) =>
      key === "auto" ? forest.toggle_changeable() : forest.set_weather(Number(key)),
    );
    this.#row(
      "mode",
      [
        ["tour", "Tour"],
        ["walk", "Walk"],
        ["fly", "Fly"],
      ],
      (key) => forest.take(key),
    );
    this.#row("biomes", numbered(forest.biome_names()), (key) => forest.go_to(Number(key)));
    this.#row(
      "tier",
      [
        ["auto", "Auto"],
        ["low", "Low"],
        ["medium", "Medium"],
        ["high", "High"],
      ],
      (key) => forest.set_detail(key),
    );
  }

  #wireTime() {
    const forest = this.#forest;
    $("time").addEventListener("input", () => {
      forest.set_hour(Number($("time").value));
      $("clock").textContent = clock(Number($("time").value));
    });
    $("play").onclick = this.#act(() => forest.toggle_time());
    $("rate").oninput = this.#act((e) => forest.set_rate(2 ** e.target.value));
  }

  #wireLens() {
    const forest = this.#forest;
    $("focal").oninput = this.#act((e) => forest.set_focal(FOCAL.value(e.target.value)));
    $("fstop").oninput = this.#act((e) => forest.set_aperture(APERTURE.value(e.target.value)));
    $("ev").oninput = this.#act((e) => forest.set_exposure(Number(e.target.value)));
    $("af").onclick = this.#act(() => forest.autofocus());
    $("bright").onclick = this.#act(() => this.brighten(!this.#wantsBright));
    brightScreen.addEventListener("change", () => this.brighten()); // the window is on another screen, perhaps
  }

  /** Shows the brightest things brighter than white, or not; never on a screen that would only cut them off. */
  brighten(on = this.#wantsBright) {
    this.#wantsBright = on;
    const can = brightScreen.matches && this.#forest.can_be_bright();
    if (this.#forest.bright() !== (on && can)) this.#forest.set_bright(on && can);
    $("hdr").hidden = !can;
    $("bright").setAttribute("aria-pressed", this.#forest.bright());
  }

  /** Whether they are to be brighter than white wherever the screen can do it. */
  get wantsBright() {
    return this.#wantsBright;
  }

  #wirePanels() {
    const toggles = (button, panel) => {
      $(button).onclick = this.#act(() => {
        const hidden = $(panel).hidden;
        if (narrow()) $("map").hidden = $("lens").hidden = true;
        $(panel).hidden = !hidden;
      });
    };
    toggles("bmap", "map");
    toggles("blens", "lens");
    $("map").hidden = narrow();
    addEventListener("resize", () => {
      if (!narrow() || $("map").hidden || $("lens").hidden) return; // there is room, or nothing in the way
      $("map").hidden = true;
      this.sync();
    });
    $("bsound").onclick = this.#act(() => this.#sound.toggle());
    $("bhide").onclick = () => this.#hide(true);
    $("show").onclick = () => this.#hide(false);
    $("mapc").addEventListener("click", (e) => {
      const box = $("mapc").getBoundingClientRect();
      this.#forest.jump(...offMap((e.clientX - box.left) / box.width, (e.clientY - box.top) / box.height));
      this.sync();
    });
  }

  #hide(bare) {
    document.body.classList.toggle("bare", bare);
    $("show").hidden = !bare;
  }

  #wireSeed() {
    const plant = async (seed) => {
      $("dice").disabled = $("grow").disabled = true;
      await this.#regrow(seed);
      $("dice").disabled = $("grow").disabled = false;
      this.sync();
    };
    $("seedf").addEventListener("submit", (e) => {
      e.preventDefault();
      plant(seedFrom($("seed").value.trim()));
    });
    $("dice").onclick = () => plant(Math.floor(Math.random() * 99999));
  }

  /** A thumb stick for touch screens. */
  #wireStick() {
    const stick = $("stick");
    const nub = stick.firstElementChild;
    let id = null;
    const push = (e) => {
      const box = stick.getBoundingClientRect();
      let x = ((e.clientX - box.left) / box.width) * 2 - 1;
      let y = ((e.clientY - box.top) / box.height) * 2 - 1;
      const reach = Math.max(1, Math.hypot(x, y));
      x /= reach;
      y /= reach;
      this.#forest.stick(x, y);
      nub.style.transform = `translate(${x * 30}px,${y * 30}px)`;
    };
    stick.onpointerdown = (e) => {
      id = e.pointerId;
      stick.setPointerCapture(id);
      push(e);
    };
    stick.onpointermove = (e) => e.pointerId === id && push(e);
    stick.onpointerup = stick.onpointercancel = () => {
      id = null;
      this.#forest.stick(0, 0);
      nub.style.transform = "";
    };
  }

  #wireKeys() {
    addEventListener("keydown", (e) => {
      if (e.target.type === "text" || e.ctrlKey || e.metaKey || e.altKey || e.repeat) return;
      if (e.code === "KeyH") this.#hide(!document.body.classList.contains("bare"));
      if (e.code === "KeyC") this.#act(() => this.#forest.take(NEXT_MODE[this.#forest.status().mode]))();
      if (e.code === "KeyT") this.#act(() => this.#forest.take("tour"))();
      if (e.code === "KeyM") this.#act(() => this.#sound.toggle())();
      const country = /^Digit([1-9])$/.exec(e.code)?.[1] - 1;
      if (country < this.#forest.biome_names().length) this.#act(() => this.#forest.go_to(country))();
      // Space presses a button that has the focus
      const space = e.code === "Space" && !e.target.closest?.("button");
      if (space) e.preventDefault();
      if (space || e.code === "KeyP") this.#act(() => this.#forest.toggle_time())();
    });
  }

  /** A new world: draw its map once and keep it. */
  world() {
    const map = $("mapc");
    this.#land.width = this.#land.height = map.width;
    drawMap(this.#forest, this.#land);
    $("seed").value = this.#forest.seed();
    $("count").textContent = `${this.#forest.tree_count().toLocaleString("en")} trees`;
  }

  /** Everything that changes only when somebody presses something. */
  sync() {
    const s = this.#forest.status();
    this.#mode = s.mode;
    const pressed = (id, on) => $(id).setAttribute("aria-pressed", on);
    press("mode", s.mode);
    press("tier", s.automatic ? "auto" : s.detail);
    pressed("bsound", this.#sound.on);
    pressed("bmap", !$("map").hidden);
    pressed("blens", !$("lens").hidden);
    $("play").setAttribute("aria-label", s.running ? "Pause time" : "Run time");
    $("play").classList.toggle("on", s.running);
    $("ev").value = s.exposure;
    $("rate").value = Math.log2(s.rate);
    explain("ev", "evv", `${s.exposure > 0 ? "+" : ""}${s.exposure.toFixed(1)} EV`);
    explain("rate", "ratev", s.rate < 1 ? `${Math.round(s.rate * 60)} min per min` : `${+s.rate.toFixed(1)} h per min`);
    $("stick").hidden = s.mode === "tour" || !touch();
    $("hint").hidden = s.mode === "tour" || touch();
    $("hint").textContent = HINTS[s.mode] ?? "";
    this.tick(s);
  }

  /** Everything that changes by itself; called a few times a second. */
  tick(s = this.#forest.status()) {
    if (s.mode !== this.#mode) return this.sync(); // who flies down to the ground walks on
    const idle = (id) => document.activeElement !== $(id);
    if (idle("time") || s.running) $("time").value = s.hour;
    explain("time", "clock", clock(s.hour));
    $("where").textContent = s.place + (s.freezing ? ". Cold enough here for the rain to fall as snow" : "");
    const metres = s.focus.toFixed(s.focus < 10 ? 1 : 0);
    $("optics").textContent = `${Math.round(s.focal)} mm, f/${s.aperture.toFixed(1)}, focus ${metres} m`;
    press("biomes", String(s.biome));
    press("weather", String(s.weather), s.changeable ? "auto" : ""); // changeable weather moves on by itself
    if (!$("lens").hidden) {
      explain("focal", "focalv", `${Math.round(s.focal)} mm`);
      explain("fstop", "fstopv", `f/${s.aperture.toFixed(1)}`);
      $("focusv").textContent = `${s.held ? "Held" : "Auto"}, ${metres} m`;
      if (idle("focal")) $("focal").value = FOCAL.slider(s.focal);
      if (idle("fstop")) $("fstop").value = APERTURE.slider(s.aperture);
      $("fps").textContent = `${Math.round(s.fps)} frames a second, ${s.detail} detail`;
    }
    if (!$("map").hidden) {
      const g = $("mapc").getContext("2d");
      g.drawImage(this.#land, 0, 0);
      drawWalker(g, this.#land.width, s);
    }
  }

  /** Mark for a moment what the lens was told to focus on. */
  reticle(x, y) {
    const mark = $("reticle");
    mark.style.left = `${x}px`;
    mark.style.top = `${y}px`;
    mark.hidden = false;
    clearTimeout(this.fading);
    this.fading = setTimeout(() => (mark.hidden = true), 900);
  }
}
