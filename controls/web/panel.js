// The controls of a scene on a page, made from its scene.json: sections, of which one is open at a time, and a way to put
// them all aside and come back to the very control that one was at. What a control does is up to the scene, see
// controls/src/panel.rs. How it looks: panel.css, and the colors that a page sets.
//
// `scene` has these calls of its Panel: set_control(id, value), act(id, luck), control(id), news().

import { RATES, RESOLUTIONS } from "./hands.js";

const pairs = (list) => ({ choices: list.map(([, name]) => name), values: list.map(([value]) => value) });

/** What scenes have in common. A scene.json only names these in its sections. `kept`: for the next visit. */
const COMMON = {
  hour: { name: "Time", from: 0, to: 24, step: 0.05, default: 12 },
  resolution: { name: "Resolution", ...pairs(RESOLUTIONS), default: 0, kept: true },
  rate: { name: "Frames a second", ...pairs(RATES), default: 1, kept: true },
  gsr2: { name: "Upscaling", choices: ["Off", "GSR 2"], default: 0, kept: true },
  speed: { name: "Speed", info: true },
};

const ICONS = {
  hide: "M6 9.5l6 6 6-6",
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

/** The sections of a scene.json for somebody who looks at the scene, each with its controls in full. */
export function sections(about) {
  const all = new Map(Object.entries(COMMON).map(([id, c]) => [id, { id, ...c }]));
  for (const s of about.settings) {
    // some choices make sense only for a wallpaper that nobody touches; they are the last ones
    const choices = Array.isArray(s.wallpaper_only) ? s.choices.filter((c) => !s.wallpaper_only.includes(c)) : s.choices;
    if (s.id) all.set(s.id, choices ? { ...s, choices } : { ...s });
  }
  for (const l of about.live ?? []) all.set(l.id, { ...all.get(l.id), ...l });
  return about.sections.map(({ name, controls }) => ({
    name,
    controls: controls.map((id) => all.get(id) ?? (() => { throw new Error(`scene.json has no control ${id}`); })()),
  }));
}

/**
 * about: the scene.json.
 * scene(): the scene, or nothing while there is none.
 * canvas: gets the keyboard back once the controls are put aside.
 * keep: where some choices stay for the next visit, get(id, other) and set(id, value).
 * changed(id, value): something is another way now, whoever has done that.
 */
export function panel({ about, scene, canvas, keep, changed = () => {} }) {
  const all = new Map(); // id: { about, value, show(value), row }
  const tabs = make("div", { className: "tabs" });
  const sheet = make("div", { className: "sheet", id: "sheet" });
  const back = button({ className: "back", title: "Back to the controls (H)", hidden: true });
  const word = make("p", { className: "word", hidden: true });
  word.setAttribute("role", "status");
  const root = make("div", { className: "panel" });

  // where one is: this stays while the controls are put aside
  let open = 0; // the section
  let at = null; // the control that was used last
  let aside = false;
  let waking;

  const groups = sections(about).map(({ name, controls }, i) => {
    const group = make("section", { hidden: i > 0 });
    group.setAttribute("aria-label", name);
    for (const c of controls) group.append(row(c, name, i));
    const tab = button({ textContent: name, onclick: () => (i === open ? hide() : show(i)) });
    tab.setAttribute("aria-controls", "sheet");
    tabs.append(tab);
    return { name, group, tab, top: 0 };
  });
  sheet.append(...groups.map((g) => g.group));

  const tools = make("div", { className: "tools" });
  const full = button({ innerHTML: icon("full"), title: "Full screen (F)", onclick: fill });
  full.setAttribute("aria-label", "Full screen");
  full.hidden = !document.documentElement.requestFullscreen;
  const away = button({ innerHTML: icon("hide"), title: "See the picture alone (H)", onclick: () => hide() });
  away.setAttribute("aria-label", "Hide the controls");
  tools.append(full, away);
  const up = button({ innerHTML: icon("up") }), down = button({ innerHTML: icon("down") });
  up.setAttribute("aria-label", "Up");
  down.setAttribute("aria-label", "Down");
  const lift = make("div", { className: "lift", hidden: true }, up, down);
  back.onclick = (e) => show(open, !e.detail);
  root.append(sheet, make("div", { className: "bar" }, tabs, tools), back);
  document.body.append(word, lift, root);

  /** One control: its name, what it is set to, and the thing itself. */
  function row(c, section, index) {
    const label = make("span", { textContent: c.name, id: `label-${c.id}` });
    const says = make("output", {});
    const e = make("div", { className: "control" }, make("div", { className: "name" }, label, says));
    e.dataset.id = c.id;
    if (c.name === section) e.classList.add("plain"); // the section says it already
    const it = { about: c, row: e, value: undefined, text: () => "", show: () => {} };
    const use = (value) => {
      at = c.id;
      groups[index].top = sheet.scrollTop;
      if (c.kept) keep?.set(c.id, value);
      scene()?.set_control(c.id, value);
      look();
    };
    if (c.info) {
      says.className = "info";
      it.write = (text) => { says.textContent = text; };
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
      it.look = () => c.actions.forEach((a, i) => { list[i].disabled = scene().control(a.id) === 0; });
      e.append(group(list, label));
    } else if (c.choices || c.toggle) {
      if (c.toggle) e.classList.add("toggle");
      const names = c.choices ?? ["Off", "On"];
      const values = c.values ?? names.map((_, i) => i);
      const list = names.map((name, i) => button({ textContent: name, title: c.titles?.[i] ?? "", onclick: () => use(values[i]) }));
      const nearest = (v) => values.reduce((best, x, i) => (Math.abs(x - v) < Math.abs(values[best] - v) ? i : best), 0);
      it.text = () => names[nearest(it.value)];
      it.show = (v) => list.forEach((b, i) => b.setAttribute("aria-pressed", i === nearest(v)));
      e.append(group(list, label, names.length > 5));
    } else {
      const slider = make("input", { type: "range", min: c.from, max: c.to, step: c.step ?? (c.to - c.from) / 100 });
      slider.setAttribute("aria-labelledby", label.id);
      it.text = () => (c.id === "hour" ? clock(it.value) : c.from === 0 && c.to === 1 ? `${Math.round(it.value * 100)}\u00a0%` : String(+it.value.toFixed(2)));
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
    all.set(c.id, it);
    return e;
  }
  /** Buttons that belong together. `strip`: too many for a phone, where they stay in one row that scrolls. */
  function group(list, label, strip = false) {
    const g = make("div", { className: strip ? "choices strip" : "choices" }, ...list);
    g.setAttribute("role", "group");
    g.setAttribute("aria-labelledby", label.id);
    return g;
  }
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
    lift.hidden = !(aside && matchMedia("(pointer:coarse)").matches);
  }
  /** The way back fades while nobody does anything, so that there is only the picture. */
  function wake() {
    if (!aside) return;
    back.classList.remove("faded");
    clearTimeout(waking);
    waking = setTimeout(() => back.classList.add("faded"), 8000);
  }
  for (const what of ["pointerdown", "pointermove", "keydown"]) addEventListener(what, wake, { passive: true });

  function fill() {
    const page = document.documentElement;
    // not every frame that a page is in allows it
    (document.fullscreenElement ? document.exitFullscreen() : page.requestFullscreen?.())?.catch(() => {});
  }

  let saying = 0; // until when something is said, in milliseconds
  let news;
  /** Shows how the scene stands now. */
  function look() {
    const s = scene();
    if (!s) return;
    for (const [id, it] of all) {
      it.look?.();
      const v = it.about.info || it.about.actions ? undefined : s.control(id);
      if (v === undefined || (it.value !== undefined && Math.abs(v - it.value) < 1e-4)) continue;
      const first = it.value === undefined;
      it.value = v;
      it.show(v);
      if (!first) changed(id, v);
    }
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
      else word.hidden = false;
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

  let looked = 0;
  show(0);
  return {
    show, hide, fill, up, down, quiet,
    toggle: () => (aside ? show(open, true) : hide()),
    /** Somebody has tapped the picture: they want to see it. */
    tapped: () => hide(),
    /** Says something for a while, in milliseconds. */
    say(text, long) {
      if (news !== undefined) return;
      word.textContent = text;
      word.hidden = false;
      saying = performance.now() + long;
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
        if (but.includes(id) || c.info || c.actions || id === "hour" && it.value === undefined) continue;
        const start = c.values ? c.values[c.default] : c.default ?? 0;
        let v = it.value ?? (c.kept ? keep?.get(id, start) : start);
        if (c.values && !c.values.includes(v) && it.value === undefined) v = start;
        scene().set_control(id, v);
      }
      look();
    },
    /** What a control is set to before anybody has touched it. */
    first: (id) => all.get(id).about.default,
  };
}
