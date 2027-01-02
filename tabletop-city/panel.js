// The controls of a scene on a page, made from its scene.json: sections, of which one is open at a time, and a way to put
// them all aside and come back to the very control that one was at. What a control does is up to the scene, see
// controls/src/panel.rs. How it looks: panel.css, and the colors that a page sets.
//
// `scene` has these calls of its Panel: set_control(id, value), act(id, luck), control(id), news().

import { RATES, RESOLUTIONS } from "./hands.js";

const pairs = (list) => ({ choices: list.map(([, name]) => name), values: list.map(([value]) => value) });

/** What scenes have in common. A scene.json only names these in its sections. `kept`: for the next visit. One that the scene, or the app around it, knows nothing of is not shown. */
const COMMON = {
  day: { name: "Time of day", choices: ["Real time", "Fixed", "Fast"], default: 0 },
  hour: { name: "Time", from: 0, to: 24, step: 0.05, default: 12 },
  resolution: { name: "Resolution", ...pairs(RESOLUTIONS), default: 0, kept: true },
  rate: { name: "Frames a second", ...pairs(RATES), default: 1, kept: true },
  gsr2: { name: "Upscaling", choices: ["Off", "GSR 2"], default: 0, kept: true },
  speed: { name: "Speed", info: true },
  overlay: { name: "Show the speed in all scenes", toggle: true },
  quality: { name: "Detail", choices: ["Low", "Medium", "High"], default: 1, kept: true },
  rays: { name: "Ray tracing", toggle: true, about: "True reflections, soft shadows and light from all sides. Much more work." },
  baked: { name: "Baked light", toggle: true, about: "Light from all sides, as rays find it, but looked for only when the sun has moved on. Hardly any more work. Ray tracing takes its place." },
  metalfx: { name: "MetalFX", toggle: true, about: "Draws fewer pixels, and Apple's MetalFX fills in the others." },
  hdr: { name: "HDR", toggle: true, about: "The sun and lamps are brighter than white, as far as the screen goes. Not in live wallpapers on Android." },
  motion: { name: "Move with the phone", toggle: true },
  sound: { name: "Sound", toggle: true },
  tools: { name: "More", actions: [{ id: "benchmark", name: "Benchmark" }, { id: "license", name: "License of GSR 2" }] },
};
/** Names for several of them. */
const GROUPS = {
  hour: ["day", "hour"],
  performance: ["speed", "overlay", "quality", "resolution", "rate", "rays", "baked", "gsr2", "metalfx", "hdr", "tools"],
};

const ICONS = {
  hide: "M6 9.5l6 6 6-6",
  info: "M12 3a9 9 0 1 0 0 18a9 9 0 1 0 0-18M12 11v5.5M12 7.5v.1",
  back: "M6 14.5l6-6 6 6",
  full: "M4 9V4h5M15 4h5v5M20 15v5h-5M9 20H4v-5",
  up: "M12 19V5M6 11l6-6 6 6",
  down: "M12 5v14M6 13l6 6 6-6",
};
const icon = (name) => `<svg viewBox="0 0 24 24" aria-hidden="true"><path d="${ICONS[name]}"/></svg>`;

function make(tag, props = {}, ...children) {
  const e = Object.assign(document.createElement(tag), props);
  e.append(...children);
  return e;
}
const button = (props, ...children) => make("button", { type: "button", ...props }, ...children);

const clock = (hour) => {
  const m = Math.round(hour * 60) % 1440;
  return `${Math.floor(m / 60)}:${String(m % 60).padStart(2, "0")}`;
};

/** What only tells more about a control. In the app a setting takes nothing else from `live`. */
const WORDS = ["about", "words", "unit", "pictures", "rows"];

/** Choices that are kept for the next visit, where the browser allows it. All pages are on one site, so each has a `prefix` of its own. */
export function keeper(prefix) {
  return {
    get(id, other) { try { return JSON.parse(localStorage.getItem(prefix + id)) ?? other; } catch { return other; } },
    set(id, value) { try { localStorage.setItem(prefix + id, JSON.stringify(value)); } catch { /* then it lasts until the page is closed */ } },
  };
}

/** The sections of a scene.json, each with its controls in full. `app`: for the app, where one sets up a wallpaper; otherwise for a page, where one only looks. */
export function sections(about, app = false) {
  const all = new Map(Object.entries(COMMON).map(([id, c]) => [id, { id, ...c }]));
  for (const s of about.settings) {
    // some choices make sense only for a wallpaper that nobody touches; they are the last ones
    if (s.wallpaper_only === true && !app) continue;
    const choices = Array.isArray(s.wallpaper_only) && !app ? s.choices.filter((c) => !s.wallpaper_only.includes(c)) : s.choices;
    if (s.id) all.set(s.id, choices ? { ...s, choices } : { ...s });
  }
  const live = about.live ?? [];
  // on a page the scene may find out for itself what suits the device
  if (!app) Object.assign(all.get("quality"), { choices: ["Auto", "Low", "Medium", "High"], values: [3, 0, 1, 2], default: 0 });
  for (const l of live) {
    const known = all.get(l.id);
    if (!app) all.set(l.id, { ...known, ...l });
    else if (known) all.set(l.id, { ...known, ...Object.fromEntries(Object.entries(l).filter(([k]) => WORDS.includes(k))) });
  }
  return about.sections.map(({ name, controls }) => ({
    name,
    controls: controls.flatMap((id) => GROUPS[id] ?? [id]).flatMap((id) => {
      if (all.has(id)) return [all.get(id)];
      if (about.settings.some((s) => s.id === id) || live.some((l) => l.id === id)) return []; // not for here
      throw new Error(`scene.json has no control ${id}`);
    }),
  }));
}

/**
 * about: the scene.json.
 * scene(): the scene, or nothing while there is none.
 * canvas: gets the keyboard back once the controls are put aside.
 * keep: a `keeper`, where some choices stay for the next visit.
 * changed(id, value): something is another way now, whoever has done that.
 * app: the panel lies over the scene in the app. shown(aside): the controls have come, or have been put aside.
 *
 * A scene may also have refuses(id): why a control can't be used here, in words. With controls that have `changes` in
 * their description it has choices(id): the names of what there is to choose from now.
 *
 * title: the heading that the "i" goes next to once help() has said what there is to know. Without one it goes into the bar.
 *
 * own: what only this page has, by id: the element for a control with `own` in its description, such as a map.
 */
export function panel({ about, scene, canvas, keep, changed = () => {}, app = false, shown = () => {}, own = {}, title = document.querySelector("h1") }) {
  for (const [name, value] of Object.entries(about.theme ?? {})) document.documentElement.style.setProperty(`--${name}`, name === "round" ? `${value}px` : value);
  const all = new Map(); // id: { about, value, show(value), row }
  const tabs = make("div", { className: "tabs" });
  const sheet = make("div", { className: "sheet", id: "sheet" });
  const back = button({ className: "back", title: "Back to the controls (H)", hidden: true });
  const word = make("p", { className: "word", hidden: true });
  word.setAttribute("role", "status");
  const root = make("div", { className: "panel" });
  // what the scene is and how one moves in it, for those who ask
  const card = make("div", { className: "help", id: "help", hidden: true });
  const info = button({ className: "ask", innerHTML: icon("info"), title: "About this scene" });
  info.setAttribute("aria-label", "About this scene");
  info.setAttribute("aria-controls", "help");
  const tell = (on) => {
    card.hidden = !on;
    info.setAttribute("aria-expanded", on);
    if (on && title) card.style.top = `${Math.round((title.closest("header") ?? title).getBoundingClientRect().bottom + 8)}px`;
    shown(aside);
  };
  info.onclick = () => tell(card.hidden);
  card.onclick = () => tell(false);

  // where one is: this stays while the controls are put aside
  let open = 0; // the section
  let at = null; // the control that was used last
  let aside = false;
  let waking;

  const groups = sections(about, app).map(({ name, controls }, i) => {
    const group = make("section", { hidden: i > 0 });
    group.setAttribute("aria-label", name);
    for (const c of controls) if (!c.own || own[c.id]) group.append(row(c, name, i, controls.length === 1));
    const tab = button({ textContent: name, onclick: () => (i === open ? hide() : show(i)) });
    tab.setAttribute("aria-controls", "sheet");
    tabs.append(tab);
    return { name, group, tab, top: 0, ids: controls.map((c) => c.id).filter((id) => all.has(id)) };
  });
  sheet.append(...groups.map((g) => g.group));

  const tools = make("div", { className: "tools" });
  const full = button({ innerHTML: icon("full"), title: "Full screen (F)", onclick: fill });
  full.setAttribute("aria-label", "Full screen");
  full.hidden = app || !document.documentElement.requestFullscreen;
  const away = button({ innerHTML: icon("hide"), title: "See the picture alone (H)", onclick: () => hide() });
  away.setAttribute("aria-label", "Hide the controls");
  tools.append(full, away);
  const up = button({ innerHTML: icon("up") }), down = button({ innerHTML: icon("down") });
  up.setAttribute("aria-label", "Up");
  down.setAttribute("aria-label", "Down");
  const lift = make("div", { className: "lift", hidden: true }, up, down);
  back.onclick = (e) => show(open, !e.detail);
  root.append(sheet, make("div", { className: "bar" }, tabs, tools), back);
  document.body.append(word, card, lift, root);

  /** One control: its name, what it is set to, and the thing itself. `only`: there is nothing else in its section. */
  function row(c, section, index, only) {
    const label = make("span", { textContent: c.name, id: `label-${c.id}` });
    const says = make("output", {});
    const e = make("div", { className: "control" }, make("div", { className: "name" }, label, says));
    e.dataset.id = c.id;
    const about = make("small", { textContent: c.about ?? "", hidden: !c.about });
    if (c.name === section) e.classList.add("plain"); // the section says it already
    const it = { about: c, row: e, small: about, value: undefined, text: () => "", show: () => {} };
    const use = (value) => {
      at = c.id;
      groups[index].top = sheet.scrollTop;
      if (c.kept) keep?.set(c.id, value);
      scene()?.set_control(c.id, value);
      look();
    };
    if (c.info) {
      says.className = "info";
      e.hidden = true;
      it.write = (text) => {
        says.textContent = text;
        e.hidden = false;
      };
    } else if (c.own) {
      for (const what of ["pointerdown", "focusin"]) own[c.id].addEventListener(what, () => { at = c.id; });
      e.append(own[c.id]);
    } else if (c.actions) {
      const list = c.actions.map((a) => {
        const b = button({ textContent: a.name, title: a.about ?? "" });
        b.onclick = () => {
          at = c.id;
          scene()?.act(a.id, Math.random());
          look();
        };
        return b;
      });
      it.look = () => {
        const known = c.actions.map((a) => scene().control(a.id));
        list.forEach((b, i) => {
          b.hidden = known[i] === undefined;
          b.disabled = known[i] === 0;
        });
        e.hidden = known.every((v) => v === undefined);
      };
      const box = group(list, label);
      box.classList.add("acts");
      e.append(box);
    } else if (c.choices || c.toggle) {
      const turned = c.choices?.join() === "On,Off"; // off comes first everywhere
      if (c.toggle || turned || c.choices.join() === "Off,On") e.classList.add("toggle");
      let names = c.choices ?? ["Off", "On"], list = [];
      const values = c.values ?? names.map((_, i) => i);
      const value = (i) => values[i] ?? i;
      const nearest = (v) => names.findIndex((_, i) => Math.abs(value(i) - v) < 0.01); // -1: none of them, such as after walking away
      const fresh = () => {
        list = names.map((name, i) => {
          const b = button({ textContent: name, title: c.titles?.[i] ?? "", onclick: () => use(value(i)) });
          if (c.pictures) { // all of them side by side in one file
            const picture = make("span", {});
            Object.assign(picture.style, { backgroundImage: `url(${c.pictures})`, backgroundSize: `${names.length * 100}% auto`, backgroundPositionX: `${(i / Math.max(1, names.length - 1)) * 100}%` });
            b.prepend(picture);
          }
          return b;
        });
        return list;
      };
      it.text = () => names[nearest(it.value)] ?? "";
      it.show = (v) => list.forEach((b, i) => b.setAttribute("aria-pressed", i === nearest(v)));
      const box = group(turned ? fresh().toReversed() : fresh(), label, names.length > 5 && !c.pictures && !only);
      if (only && names.length > 5) box.classList.add("grid");
      if (c.pictures) {
        box.classList.add("pictures");
        box.style.setProperty("--few", names.length === 4 ? 4 : Math.min(names.length, 3)); // no picture is left over on a phone
        box.style.setProperty("--all", Math.min(names.length, 6));
      }
      if (c.rows) { // each choice of another control has a row of pictures
        it.look = () => {
          const { about: { choices }, value = 0 } = all.get(c.rows);
          for (const { style } of box.querySelectorAll("span")) {
            style.backgroundSize = `${names.length * 100}% ${choices.length * 100}%`;
            style.backgroundPositionY = `${(value / Math.max(1, choices.length - 1)) * 100}%`;
          }
        };
      }
      if (c.changes) { // the scene says what there is to choose from just now
        it.look = () => {
          const now = scene().choices(c.id);
          if (now.join() === names.join()) return;
          names = [...now];
          box.replaceChildren(...fresh());
          box.classList.toggle("strip", names.length > 5 && !only);
          if (it.value !== undefined) it.show(it.value);
        };
      }
      e.append(box);
    } else {
      const slider = make("input", { type: "range", min: c.from, max: c.to, step: c.step ?? +((c.to - c.from) / 100).toPrecision(6) }); // rounded, or a hundred steps may go a hair past the end, and nobody gets there
      slider.setAttribute("aria-labelledby", label.id);
      it.text = () => (c.words ? (c.words.find(([to]) => it.value <= to) ?? c.words.at(-1))[1] : c.id === "hour" ? clock(it.value) : c.from === 0 && c.to === 1 ? `${Math.round(it.value * 100)}\u00a0%` : String(+it.value.toFixed(2)) + (c.unit ? `\u00a0${c.unit}` : ""));
      it.show = (v) => {
        slider.value = v;
        slider.setAttribute("aria-valuetext", says.textContent = it.text());
      };
      slider.oninput = () => use(+slider.value);
      // while a slider is held, all the others make way for the picture
      slider.addEventListener("pointerdown", () => alone(e, true));
      for (const end of ["pointerup", "pointercancel", "lostpointercapture"]) slider.addEventListener(end, () => alone(e, false));
      e.append(slider);
    }
    e.append(about);
    all.set(c.id, it);
    return e;
  }
  /** Buttons that belong together. `strip`: too many for a phone, where they stay in one row that scrolls. */
  function group(list, label, strip = false) {
    const g = make("div", { className: strip ? "choices strip" : "choices" }, ...list);
    g.setAttribute("role", "group");
    g.setAttribute("aria-labelledby", label.id);
    g.addEventListener("scroll", () => fade(g), { passive: true });
    return g;
  }
  /** Lets a row fade out on the side where it goes on. */
  function fade(strip) {
    const left = strip.scrollLeft, right = strip.scrollWidth - strip.clientWidth - left;
    strip.style.setProperty("--left", left > 2 ? "28px" : "0px");
    strip.style.setProperty("--right", right > 2 ? "28px" : "0px");
  }
  /** Fits what is open to the room there is. */
  function fit() {
    tabs.classList.remove("tight");
    tabs.classList.toggle("tight", tabs.scrollWidth > tabs.clientWidth + 1);
    const seen = (what) => sheet.querySelectorAll(`section:not([hidden]) ${what}`);
    for (const strip of seen(".strip")) fade(strip);
    for (const box of seen(".choices:not(.strip, .grid, .pictures, .acts)")) { // closer together rather than one left over on a second line
      box.classList.remove("tight");
      const all = [...box.children].filter((e) => !e.hidden);
      box.classList.toggle("tight", all.length > 1 && all.at(-1).offsetTop > all[0].offsetTop);
    }
  }
  new ResizeObserver(fit).observe(root);
  function alone(e, on) {
    root.classList.toggle("alone", on);
    e.classList.toggle("held", on);
  }

  /** Opens a section as it was left. `focus`: the keyboard goes on where it was. */
  function show(i = open, focus = false) {
    const from = open;
    if (!aside) groups[from].top = sheet.scrollTop;
    aside = false;
    open = i;
    groups.forEach((g, k) => {
      g.group.hidden = k !== i;
      g.tab.setAttribute("aria-expanded", k === i);
    });
    lay();
    look();
    sheet.scrollTop = groups[i].top;
    const { tab, group } = groups[i];
    fit();
    tabs.scrollTo({ left: tab.offsetLeft - (tabs.clientWidth - tab.offsetWidth) / 2 });
    for (const strip of group.querySelectorAll(".strip")) {
      const b = strip.querySelector("[aria-pressed=true]");
      if (b) strip.scrollTo({ left: b.offsetLeft - (strip.clientWidth - b.offsetWidth) / 2 });
    }
    const last = group.querySelector(`[data-id="${at}"]`);
    if (!last) at = null;
    if (from === i && last) { // shows where one was
      last.classList.remove("here");
      void last.offsetWidth;
      last.classList.add("here");
    }
    if (focus) ((last && (last.querySelector("input, [aria-pressed=true]") ?? last.querySelector("button:enabled"))) ?? tab).focus({ preventScroll: true });
  }
  /** Puts the controls aside. What stays is a way back to where one was. */
  function hide() {
    if (aside) return;
    groups[open].top = sheet.scrollTop;
    if (!card.hidden) tell(false);
    aside = true;
    lay();
    look();
    wake();
    canvas.focus({ preventScroll: true });
  }
  function lay() {
    root.classList.toggle("aside", aside);
    document.body.classList.toggle("aside", aside);
    back.hidden = !aside;
    shown(aside);
    lift.hidden = app || !(aside && matchMedia("(pointer:coarse)").matches);
  }
  /** The way back fades while nobody does anything, so that there is only the picture. */
  function wake() {
    if (!aside) return;
    back.classList.remove("faded");
    clearTimeout(waking);
    waking = setTimeout(() => back.classList.add("faded"), 8000);
  }
  for (const what of ["pointerdown", "pointermove", "keydown"]) addEventListener(what, wake, { passive: true });

  addEventListener("keydown", (e) => { if (e.key === "Escape") card.hidden ? hide() : tell(false); });

  function fill() {
    const page = document.documentElement;
    // not every frame that a page is in allows it
    (document.fullscreenElement ? document.exitFullscreen() : page.requestFullscreen?.())?.catch(() => {});
  }

  let saying = 0; // until when something is said, in milliseconds
  let said = "";
  let news;
  /** Shows how the scene stands now. */
  function look() {
    const s = scene();
    if (!s) return;
    for (const [id, it] of all) {
      it.look?.();
      if (it.about.info || it.about.actions || it.about.own) continue;
      const v = s.control(id);
      it.row.hidden = v === undefined;
      const no = s.refuses?.(id);
      if (no !== it.no) {
        it.no = no;
        it.row.classList.toggle("off", !!no);
        for (const b of it.row.querySelectorAll("button, input")) b.disabled = !!no;
        it.small.textContent = no ?? it.about.about ?? "";
        it.small.hidden = !it.small.textContent;
      }
      if (v === undefined || (it.value !== undefined && Math.abs(v - it.value) < 1e-4)) continue;
      const first = it.value === undefined;
      it.value = v;
      it.show(v);
      if (!first) changed(id, v);
    }
    for (const g of groups) g.tab.hidden = g.ids.every((id) => all.get(id).row.hidden);
    const last = all.get(at);
    const text = last ? [last.about.name, last.value === undefined ? "" : last.text()] : [groups[open].name, ""];
    if (aside && back.dataset.text !== text.join()) {
      back.dataset.text = text.join();
      back.innerHTML = icon("back");
      back.append(make("span", { textContent: text[0] }), make("b", { textContent: text[1] }));
      back.setAttribute("aria-label", `Back to the controls: ${text.join(" ")}`);
    }
    const now = s.news();
    if (now !== undefined) word.textContent = now;
    if (now !== undefined || news !== undefined) word.hidden = now === undefined;
    news = now;
    if (saying && now === undefined) {
      if (performance.now() > saying) quiet();
      else {
        word.textContent = said;
        word.hidden = false;
      }
    }
  }
  /** What was said has been read, or will be soon. */
  function quiet(ms = 0) {
    if (ms) {
      saying = Math.min(saying, performance.now() + ms);
      return;
    }
    saying = 0;
    if (news === undefined) word.hidden = true;
  }

  let looked = -100;
  let begun = false; // a scene has been told how it was kept
  show(0);
  return {
    show, hide, fill, up, down, quiet,
    toggle: () => (aside ? show(open, true) : hide()),
    /** Somebody has tapped the picture: they want to see it. */
    tapped: () => hide(),
    /** What the scene is and how one moves in it, each on lines of its own. It is shown to those who ask for it. */
    help(...lines) {
      card.replaceChildren(...lines.filter(Boolean).map((l) => make("p", { textContent: l })));
      if (!info.isConnected) title ? title.append(info) : tools.prepend(info);
    },
    /** Says something for a while, in milliseconds. News of the scene goes first. */
    say(text, long) {
      said = text;
      saying = performance.now() + long;
      if (news !== undefined) return;
      word.textContent = text;
      word.hidden = false;
    },
    /** A line that is only there to be read. */
    info(id, text) { all.get(id)?.write?.(text); },
    /** Once per frame. Ten times a second is enough to see how the scene stands. */
    look(now) {
      if (now - looked < 100) return;
      looked = now;
      look();
    },
    /** Tells a scene that has just been made how all of it stood, or how it was kept. `but`: ids that it knows already. */
    restore(but = []) {
      for (const [id, it] of all) {
        const c = it.about;
        // the first scene has values of its own, which say nothing about what somebody wants
        const was = begun ? it.value : undefined;
        if (but.includes(id) || c.info || c.actions || c.own || id === "hour" && was === undefined) continue;
        const start = c.values ? c.values[c.default] : c.default ?? 0;
        let v = was ?? (c.kept ? keep?.get(id, start) : start);
        if (c.values && !c.values.includes(v) && was === undefined) v = start;
        scene().set_control(id, v);
      }
      begun = true;
      look();
    },
    /** Whether the controls are put aside. */
    get aside() { return aside; },
    /** What a control is set to before anybody has touched it. */
    first: (id) => all.get(id).about.default,
  };
}
