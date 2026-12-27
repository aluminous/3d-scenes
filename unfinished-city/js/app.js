'use strict';
/* ---------------------------------------------------------------------------
   app.js : the sheet on the board
   Loads the city, draws each sheet on, keeps the camera moving, and listens
   for the reader's hands.
--------------------------------------------------------------------------- */
{
  const { V, clamp, lerp, smooth } = UC;
  const $ = (id) => document.getElementById(id), root = document.documentElement, sheet = $('sheet'), page = $('page');
  const calm = matchMedia('(prefers-reduced-motion: reduce)').matches, touch = matchMedia('(pointer: coarse)').matches;
  /* every sheet has an address of its own: #the-falls, #low-water */
  const slug = (s) => s.name.toLowerCase().replace(/[^a-z0-9]+/g, '-'), asked = () => sheets.findIndex((s) => '#' + slug(s) === location.hash);
  let own = ''; /* the address the page gave itself: not a wish of the reader's */
  const address = () => { own = '#' + slug(sheets[S.i]); if (location.hash !== own) try { location.replace(location.href.replace(/#.*/, '') + own); } catch (e) { /* the drawing does not need it */ } };

  const S = {
    i: 0, t: 0, world: 3, draw: 0, phase: 'wait', clock: 0, hold: calm, fly: false, free: false, night: false, flip: false, bare: false, open: 0,
    look: { yaw: 0, pitch: 0, ty: 0, tp: 0 }, zoom: 1, tz: 1, idle: 0, keys: new Set(), sun: [-2.2, 0.8], turn: null, me: null, vel: [0, 0, 0], tick: -1,
  };
  let E, city, drive, sheets, last = 0;

  /* ------------------------------ lettering ------------------------------ */
  const wobble = (r, a) => (r() - 0.5) * a;
  function marks(b) { /* an underline for pointing at a word, a ring for one that is switched on */
    const w = b.offsetWidth, h = b.offsetHeight, r = UC.rng(w * 31 + h + b.id.length * 7), iw = (b.querySelector('.hand')?.getBoundingClientRect().width || w) / 2, cx = w / 2, cy = h / 2;
    const ring = [], n = 15; for (let i = 0; i <= n; i++) { const a = -2.2 + i / n * 6.9, q = 1 + i / n * 0.05; ring.push([cx + Math.cos(a) * (iw + 9) * q + wobble(r, 1.6), cy + Math.sin(a) * 13.5 * q + wobble(r, 1.4)]); }
    const curve = (p) => p.reduce((d, q, i) => d + (i ? (i === p.length - 1 ? `L${q[0].toFixed(1)} ${q[1].toFixed(1)}` : `Q${q[0].toFixed(1)} ${q[1].toFixed(1)} ${((q[0] + p[i + 1][0]) / 2).toFixed(1)} ${((q[1] + p[i + 1][1]) / 2).toFixed(1)}`) : `M${q[0].toFixed(1)} ${q[1].toFixed(1)}`), '');
    const m = b.querySelector('.mark') || b.appendChild(document.createElementNS('http://www.w3.org/2000/svg', 'svg')); m.setAttribute('class', 'mark'); m.setAttribute('viewBox', `0 0 ${w} ${h}`); m.setAttribute('aria-hidden', 'true');
    m.innerHTML = `<path class="under" pathLength="1" d="M${(cx - iw).toFixed(1)} ${(cy + 10 + wobble(r, 2)).toFixed(1)}Q${cx.toFixed(1)} ${(cy + 10 + wobble(r, 3)).toFixed(1)} ${(cx + iw + 2).toFixed(1)} ${(cy + 9.5 + wobble(r, 2)).toFixed(1)}"/><path class="ring" pathLength="1" d="${curve(ring)}"/>`;
  }
  const word = (b, text, h) => { let k = b.querySelector('.ink'); if (!k) { k = document.createElement('span'); k.className = 'ink'; b.prepend(k); } UC.letter(k, text, h, { weight: 0.125, seed: text.length * 77 + text.charCodeAt(0) }); };
  const say = (text, draw = true) => { const n = $('name'); n.querySelector('.sr').textContent = text; UC.letter(n.querySelector('.ink'), text, fit.name, { weight: 0.115, draw: draw && !calm, speed: 190, delay: 0.1 }); squeeze(); };
  /* where the name of the sheet and the tools share a line, the tools win */
  const squeeze = () => { sheet.classList.remove('tight'); if (fit.kind !== 'wide' && fit.kind !== 'low') return; const a = $('name').getBoundingClientRect(), b = $('b-back').getBoundingClientRect(); sheet.classList.toggle('tight', a.right + 14 > b.left + 11); };

  /* ------------------------------- the sheet ----------------------------- */
  const fit = { kind: '', name: 11.5, unit: 1, w: 1, h: 1, m: [0, 0, 0, 0] };
  function layout() {
    const w = sheet.clientWidth, h = sheet.clientHeight; if (!w || !h) return; const cs = getComputedStyle($('safe')), px = (k) => parseFloat(cs[k]) || 0, st = px('paddingTop'), sr = px('paddingRight'), sb = px('paddingBottom'), sl = px('paddingLeft');
    const kind = h < 440 && w > 620 ? 'low' : w >= 1060 ? 'wide' : w >= 560 ? 'mid' : 'phone';
    const [ml, mt, mr, mb] = { wide: [30, 30, 30, 66], mid: [22, 50, 22, 56], phone: [13, 44, 13, 92], low: [16, 14, 16, 46] }[kind], M = [ml + sl, mt + st, mr + sr, mb + sb];
    Object.assign(fit, { w, h, m: [M[0], M[3], M[2], M[1]], unit: Math.min(w, h) < 560 ? 0.82 : Math.max(1, Math.sqrt(Math.min(w / 1700, h / 1000))) });
    for (const [k, v] of Object.entries({ ml: M[0], mt: M[1], mr: M[2], mb: M[3], st, sb })) sheet.style.setProperty('--' + k, v + 'px');
    if (kind !== fit.kind) {
      fit.kind = kind; for (const k of ['wide', 'mid', 'phone', 'low']) sheet.classList.toggle(k, k === kind);
      fit.name = { wide: 11.5, mid: 11.5, phone: 9.6, low: 11 }[kind]; const first = !$('title').querySelector('.hand');
      UC.letter($('title').querySelector('.ink'), 'The unfinished city', { wide: 17, mid: 15, phone: 12, low: 12 }[kind], { weight: 0.085, twice: kind !== 'phone', seed: 3, draw: first && !calm, speed: 210 });
      say($('name').querySelector('.sr').textContent, first);
      for (const b of $('tools').querySelectorAll('button')) { word(b, kind === 'phone' && b.dataset.short ? b.dataset.short : b.dataset.word, 10.2); marks(b); }
      slip();
    } else squeeze();
    fit.fresh = true; /* loop() makes the canvas anew just before it paints: a canvas that is resized and not painted shows black */
  }
  function slip() {
    const list = touch ? [['Drag', 'Look around'], ['Pinch', 'Look closer'], ['Fly', 'Go where you look'], ['Light', 'Move the sun'], ['Back, next', 'Other sheets']]
      : [['Drag, < >', 'Look around'], ['Scroll', 'Look closer'], ['W A S D', 'Fly'], ['Q, E', 'Down, up'], ['Shift', 'Faster'], ['Space', 'Hold still'], ['1 - 9', 'Other sheets'], ['L', 'Move the light'], ['N', 'Night'], ['B', 'Flip-book'], ['F', 'Full screen'], ['H', 'Hide the lettering']];
    const ul = $('slip-list'); ul.replaceChildren(); let k = 0;
    for (const [a, b] of list) {
      const li = document.createElement('li'), key = document.createElement('b'), what = document.createElement('span'), read = document.createElement('span');
      read.className = 'sr'; read.textContent = `${a.replace('< >', 'left and right arrows').replace(' - ', ' to ')}: ${b}`; UC.letter(key, a, 9.4, { weight: 0.12 }); UC.letter(what, b, 9.4, { weight: 0.12 }); k = Math.max(k, +key.firstChild.getAttribute('width')); li.append(read, key, what); ul.append(li);
    }
    ul.style.setProperty('--k', k + 'px');
  }

  /* how finely to draw: as finely as this machine can keep up with */
  const Q = { scale: 1, cap: 9, want: 21, stage: 0, mark: null, dt: [], slow: 0, calm: 0, at: 0, hurry: false, own: false };
  const dpr = () => Math.min(window.devicePixelRatio || 1, 2);
  const floorScale = () => clamp(Math.sqrt(3.4e5 / (fit.w * fit.h * dpr() ** 2)), 0.3, 1);
  function resize() { const d = dpr() * Q.scale; E.resize(fit.w * d, fit.h * d, d * fit.unit); }
  function pace(ms) {
    if (ms > 260) { /* badly stuck: drop straight to the least, but come back fast if it was only a hiccup */
      if (++Q.slow < 3) return; Q.slow = 0; Q.dt.length = 0;
      if (Q.scale > floorScale() + 0.01) { Q.scale = floorScale(); E.lod = 2; Q.mark = null; Q.calm = 0; Q.hurry = true; resize(); } else if (!S.flip && !Q.own) flip(true);
      return;
    }
    Q.slow = 0; Q.dt.push(ms); if (Q.dt.length < 36) return;
    const m = Q.dt.sort((a, b) => a - b)[18], want = S.flip ? 95 : Q.want, low = floorScale() + 0.01; Q.dt.length = 0;
    if (m > want) {
      Q.calm = 0; Q.hurry = false;
      if (Q.mark && m > Q.mark.m * 0.94) {
        if (++Q.mark.n > 1) { /* what was given up bought no speed, so take it back: first the fineness, then the detail, then settle for this pace */
          Q.scale = Q.mark.scale; E.lod = Q.mark.lod; Q.mark = null; if (++Q.stage > 1) { Q.stage = 0; Q.want = m * 1.2; } return resize();
        }
      } else Q.mark = { m, n: 0, scale: Q.scale, lod: E.lod };
      if (!Q.stage && Q.scale > low) { if (performance.now() - Q.at < 6000) Q.cap = Q.scale * 0.94; Q.scale = Math.max(floorScale(), Q.scale * clamp(Math.sqrt(want * 0.8 / m), 0.72, 0.93)); resize(); }
      else if (E.lod < 2) E.lod = Math.min(2, E.lod + 0.35); else if (Q.scale > low) Q.stage = 0; else if (m > 60 && !Q.own) flip(true);
    } else if (!S.flip) {
      Q.mark = null; if (m < 20) { Q.want = 21; Q.stage = 0; }
      if (m < 17.6 && ++Q.calm >= (Q.hurry ? 1 : 6)) { Q.calm = 0; if (E.lod > 1) E.lod = Math.max(1, E.lod - (Q.hurry ? 0.5 : 0.25)); else if (Q.scale < Math.min(1, Q.cap) - 0.01) { Q.scale = Math.min(1, Q.cap, Q.scale * (Q.hurry ? 1.25 : 1.12)); Q.at = performance.now(); resize(); } }
    }
  }

  /* ------------------------------- turning sheets ------------------------ */
  function turnTo(i) {
    S.next = (i + sheets.length) % sheets.length; if (S.phase === 'wait') return;
    if (calm) { arrive(); S.draw = 9; S.phase = 'on'; return; }
    S.phase = 'out'; S.clock = Math.max(0, 1.1 * (1 - S.draw / 1.15)); say(sheets[S.next].name);
  }
  function arrive() {
    S.i = S.next; S.t = 0; S.world %= 3600; /* the page is blank now: nobody sees the clock wrap, and the shaders keep their precision */ S.free = false; S.me = null; if (S.fly) press('b-fly', S.fly = false); S.look = { yaw: 0, pitch: 0, ty: 0, tp: 0 }; S.zoom = S.tz = 1; S.turn = null; S.idle = 0;
    const s = sheets[S.i]; S.sun = s.sun.slice(); E.setSun(...S.sun); E.haze = s.haze ?? 1; if (calm) say(s.name, false); else if (S.phase !== 'wait' && $('name').querySelector('.sr').textContent !== s.name) say(s.name); if (S.phase !== 'wait') address();
  }
  /* time spent drawing -> how far the drawing has got */
  const TAKES = 6.4, drawn = (t) => { const k = t / TAKES; return k < 0.15 ? k / 0.15 * 0.26 : k < 0.82 ? 0.26 + (k - 0.15) / 0.67 * 0.62 : 0.88 + (k - 0.82) / 0.18 * 0.5; };
  const redraw = (from = 0) => { if (!calm) { S.phase = 'in'; S.clock = from; } };

  /* ------------------------------- controls ------------------------------ */
  const press = (id, on) => $(id).setAttribute('aria-pressed', !!on);
  const hold = (on = !S.hold) => press('b-hold', S.hold = on);
  const flip = (on) => { if (on === undefined) { on = !S.flip; Q.own = true; /* the reader has chosen, so pace() keeps out of it */ } press('b-flip', S.flip = on); if (E) E.boil = on; Q.dt.length = 0; };
  const night = () => { S.night = !S.night; press('b-night', S.night); root.classList.toggle('night', S.night); E.night = S.night ? 1 : 0; if (S.phase === 'on' || S.phase === 'in') redraw(1.3); };
  const light = () => { const a = S.turn ? S.turn.b : S.sun[0]; S.turn = { a: S.sun[0], b: a + 0.95, t: 0 }; if (calm) { S.sun[0] = S.turn.b; S.turn = null; E.setSun(...S.sun); } };
  const bare = () => { S.bare = !S.bare; sheet.classList.toggle('bare', S.bare); keys(false); };
  const whole = () => { (document.fullscreenElement ? document.exitFullscreen() : root.requestFullscreen?.())?.catch(() => {}); };
  const keys = (on) => { $('slip').hidden = !on; $('b-keys').setAttribute('aria-expanded', !!on); };
  /* leave the sheet's own camera and carry on from exactly here */
  function loosen() { if (S.free) return; S.me = pose(); S.free = true; S.look = { yaw: 0, pitch: 0, ty: 0, tp: 0 }; S.vel = [0, 0, 0]; say('Free flight'); }
  const fly = () => { if (S.phase === 'wait') return; if (!S.fly) loosen(); press('b-fly', S.fly = !S.fly); if (S.fly && S.hold) hold(false); };

  function hands() {
    $('b-back').onclick = () => turnTo((S.phase === 'out' ? S.next : S.i) - 1); $('b-next').onclick = () => turnTo((S.phase === 'out' ? S.next : S.i) + 1);
    $('b-hold').onclick = () => hold(); $('b-fly').onclick = fly; $('b-light').onclick = light; $('b-night').onclick = night; $('b-flip').onclick = () => flip(); $('b-keys').onclick = () => keys($('slip').hidden);
    const at = new Map(); let gap = 0;
    page.addEventListener('pointerdown', (e) => { if (e.button > 0) return; at.set(e.pointerId, [e.clientX, e.clientY]); page.setPointerCapture(e.pointerId); page.classList.add('held'); keys(false); gap = 0; });
    page.addEventListener('pointermove', (e) => {
      const p = at.get(e.pointerId); if (!p) return; const dx = e.clientX - p[0], dy = e.clientY - p[1]; p[0] = e.clientX; p[1] = e.clientY; S.idle = 0;
      if (at.size === 1) { const k = view().fov / fit.h * 1.05; S.look.ty += dx * k; S.look.tp += dy * k; }
      else if (at.size === 2) { const [a, b] = [...at.values()], d = Math.hypot(a[0] - b[0], a[1] - b[1]); if (gap) S.tz = clamp(S.tz * gap / Math.max(d, 1), 0.12, 1.3); gap = d; }
    });
    const up = (e) => { at.delete(e.pointerId); gap = 0; if (!at.size) page.classList.remove('held'); }; page.addEventListener('pointerup', up); page.addEventListener('pointercancel', up);
    sheet.addEventListener('wheel', (e) => { if ($('slip').contains(e.target)) return; e.preventDefault(); S.idle = 0; S.tz = clamp(S.tz * Math.exp(clamp(e.deltaY * (e.deltaMode ? 30 : 1), -120, 120) * 0.0016), 0.12, 1.3); }, { passive: false });
    const FLY = ['KeyW', 'KeyA', 'KeyS', 'KeyD', 'KeyQ', 'KeyE', 'ArrowUp', 'ArrowDown'], MOVE = [...FLY, 'ArrowLeft', 'ArrowRight', 'ShiftLeft', 'ShiftRight'];
    addEventListener('keydown', (e) => {
      if (e.ctrlKey || e.metaKey || e.altKey || S.phase === 'wait') return; const c = e.code, onButton = e.target instanceof HTMLButtonElement; S.idle = 0;
      if (MOVE.includes(c)) { if (c[0] === 'A') e.preventDefault(); S.keys.add(c); if (FLY.includes(c)) loosen(); return; } if (e.repeat) return;
      const digit = /^(?:Digit|Numpad)([1-9])$/.exec(c);
      if (c === 'Space' && !onButton) { e.preventDefault(); hold(); } else if (digit && digit[1] <= sheets.length) turnTo(digit[1] - 1); else if (c === 'KeyF') whole();
      else if (c === 'KeyL') light(); else if (c === 'KeyN') night(); else if (c === 'KeyB') flip(); else if (c === 'KeyH') bare(); else if (c === 'KeyK' || e.key === '?') keys($('slip').hidden); else if (c === 'Escape') { if (S.bare) bare(); keys(false); }
    });
    addEventListener('hashchange', () => { const i = asked(); if (location.hash !== own && i >= 0 && i !== (S.phase === 'out' ? S.next : S.i)) turnTo(i); });
    addEventListener('keyup', (e) => S.keys.delete(e.code)); addEventListener('blur', () => S.keys.clear());
  }

  /* -------------------------------- camera ------------------------------- */
  const view = () => { /* taller pages get a taller lens */
    const a = fit.w / fit.h, f = S.me ? S.me.fov : sheets[S.i].pose(S.t).fov, k = a >= 1.5 ? 1 : Math.pow(1.5 / a, 0.52); return { fov: 2 * Math.atan(Math.tan(f / 2) * k * S.zoom) };
  };
  const pose = () => { const p = S.free ? { ...S.me } : sheets[S.i].pose(S.t); p.yaw += S.look.yaw; p.pitch = clamp(p.pitch + S.look.pitch, -1.25, 1.25); return p; };
  function move(dt) {
    const L = S.look, K = S.keys, on = (...a) => +a.some((c) => K.has(c)), left = on('ArrowLeft') - on('ArrowRight');
    if (left) { S.idle = 0; L.ty += left * 1.3 * dt * view().fov * 1.05; } /* 1.3 page heights a second, as in the app */
    const k = 1 - Math.exp(-dt * 13); if (!S.free && sheets[S.i].flies && S.idle > 3.5 && !S.hold) { const q = Math.exp(-dt * 0.7); L.ty *= q; L.tp *= q; }
    const base = S.free ? S.me.pitch : sheets[S.i].pose(S.t).pitch; L.tp = clamp(L.tp, -1.25 - base, 1.25 - base); L.yaw += (L.ty - L.yaw) * k; L.pitch += (L.tp - L.pitch) * k; S.zoom *= Math.pow(S.tz / S.zoom, k);
    if (!S.free) return;
    const p = pose(), cp = Math.cos(p.pitch), F = [Math.sin(p.yaw) * cp, Math.sin(p.pitch), Math.cos(p.yaw) * cp], R = [-Math.cos(p.yaw), 0, Math.sin(p.yaw)];
    /* what lies ahead decides how fast it is safe to go */
    const ahead = E.probe(0.5, 0.5, 0.13), fast = K.has('ShiftLeft') || K.has('ShiftRight') ? 3.4 : 1, room = clamp(ahead * 0.42, 16, 90) * fast, fwd = on('KeyW', 'ArrowUp') - on('KeyS', 'ArrowDown') + (S.fly && !S.hold && !on('KeyS', 'ArrowDown') ? 1 : 0), side = on('KeyD') - on('KeyA'), rise = on('KeyE') - on('KeyQ');
    let want = V.add(V.add(V.mul(F, clamp(fwd, -1, 1) * room), V.mul(R, side * 26 * fast)), [0, rise * 26 * fast, 0]);
    const q = 1 - Math.exp(-dt * 2.6); S.vel = V.lerp(S.vel, want, q); const into = V.dot(S.vel, F), lim = Math.max(0, (ahead - 7) * 1.5); if (into > lim) S.vel = V.mad(S.vel, F, lim - into);
    const m = S.me; m.x += S.vel[0] * dt; m.z += S.vel[2] * dt; m.y = clamp(m.y + S.vel[1] * dt, city.ground(UC.mod(m.x, city.P), UC.mod(m.z, city.P)) + 7, 2300);
  }

  /* -------------------------------- a frame ------------------------------ */
  function step(dt) {
    if (S.phase === 'out') { S.clock += dt; S.draw = 1.15 * (1 - S.clock / 1.1); if (S.draw <= 0) { S.draw = 0; arrive(); S.phase = 'in'; S.clock = 0; } }
    else if (S.phase === 'in') { S.clock += dt; S.draw = drawn(S.clock); if (S.clock > TAKES) { S.phase = 'on'; S.draw = 9; } }
    if (S.turn) { const u = S.turn; u.t += dt / 2.6; S.sun[0] = lerp(u.a, u.b, UC.ease(0, 1, u.t)); if (u.t >= 1) S.turn = null; E.setSun(...S.sun); }
    const w = S.hold ? 0 : dt; S.world += w; S.idle += dt; if (!S.free) S.t += w * smooth(0.2, 1.1, S.draw);
    if (S.phase === 'on' && !S.free && !S.hold && S.t > sheets[S.i].stay && S.idle > 25) turnTo(S.i + 1);
    S.open += ((S.bare ? 0 : 1) - S.open) * (1 - Math.exp(-dt * 9)); if (Math.abs((S.bare ? 0 : 1) - S.open) < 0.004) S.open = S.bare ? 0 : 1;
    E.margin = S.open ? fit.m.map((v) => v * S.open / fit.unit) : [0, 0, 0, 0]; E.rule = Math.min(1.1, E.rule + dt * 1.3); move(dt);
  }
  function paint() { const c = pose(); c.fov = view().fov; E.heading = Math.atan2(UC.city.gx(c.z + 300) - UC.city.gx(c.z), 300); drive(S.world, c); E.frame(c, { time: S.world, draw: S.draw }); }
  /* held still, the finished sheet can be left on the table until something moves */
  let sign = '', same = 0;
  function still() {
    if (!S.hold || S.phase === 'out' || S.turn) { same = 0; return false; }
    const c = pose(), at = [c.x, c.y, c.z].map((v) => v.toFixed(3)), to = [c.yaw, c.pitch, c.roll || 0, view().fov].map((v) => v.toFixed(5));
    const s = [...at, ...to, S.world, S.draw, S.open, S.sun, S.night, S.flip, E.rule, E.haze, E.lod, E.W, E.H].join(); if (s !== sign || E.busy) { sign = s; same = 0; } return ++same > 5;
  }
  function loop(now) {
    requestAnimationFrame(loop); if (document.hidden) { last = now; return; }
    if (S.flip) { const k = Math.floor(now / 83.4); if (k === S.tick) return; S.tick = k; }
    if (touch && now - last < 10.5) return; /* sixty a second is plenty in the hand, and keeps it cool */
    const ms = Math.max(now - last, 0); last = now; /* the first frame may date from while the city was being built */
    step(Math.min(ms, 120) / 1000); if (fit.fresh) { fit.fresh = false; resize(); } if (still()) { Q.dt.length = 0; return; }
    pace(ms); paint();
  }

  /* ------------------------------- beginnings ---------------------------- */
  const tell = (text) => { $('note-text').textContent = text; $('note').hidden = false; $('tools').hidden = $('name').hidden = $('slip').hidden = true; };
  const breath = () => new Promise((f) => requestAnimationFrame(() => setTimeout(f, 0)));
  async function begin() {
    layout(); new ResizeObserver(layout).observe(sheet); await breath(); await breath();
    try { E = new UC.Engine(page, true); } catch (e) {
      return tell(String(e.message).includes('webgl2') ? 'This drawing is made with WebGL 2, which this browser has switched off or does not have. A current version of Chrome, Edge, Firefox or Safari will show it.' : 'The drawing could not be started here.');
    }
    page.addEventListener('webglcontextlost', (e) => { e.preventDefault(); S.phase = 'wait'; tell('The graphics card let go of the page. Reload to draw it again.'); });
    try {
      await breath(); E.materials(); await breath(); city = UC.city.build(7); await breath(); E.load(city.table, city.P); city.table = null; drive = UC.traffic(E, city); sheets = UC.sheets(city);
      while (!E.ready()) await breath(); E.finish();
      const px = fit.w * fit.h * dpr() ** 2; Q.scale = clamp(Math.sqrt((touch ? 1.5e6 : 2.6e6) / px), floorScale(), 1); if (touch) E.lod = 1.5; E.rule = calm ? 1.1 : 0;
      S.next = Math.max(0, asked()); arrive(); resize(); if (calm) { S.draw = 9; hold(true); } E.margin = fit.m.map((v) => v / fit.unit); S.open = 1; paint();
    } catch (e) { console.error(e); return tell('Something went wrong while setting out the city. Reloading usually fixes it.'); }
    page.classList.add('on'); say(sheets[S.i].name); hands(); S.phase = calm ? 'on' : 'in'; last = performance.now(); requestAnimationFrame(loop);
  }
  UC.app = { S, Q, fit, begin, paint, step, pace, turnTo, go: (i) => { S.next = i; arrive(); say(sheets[i].name, false); }, get E() { return E; }, get sheets() { return sheets; }, get city() { return city; } };
  begin();
}
