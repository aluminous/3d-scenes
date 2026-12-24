'use strict';
/* ---------------------------------------------------------------------------
   scene.js : one set of handles for both versions of the scene
   FIRST fits the first version, in JavaScript and WebGL; PORT the one in Rust
   and WebGPU. Both run in the page once its city stands, and leave the same
   thing behind there: window.scene.
--------------------------------------------------------------------------- */

/* Pictures come back as text, bottom row first. */
const PACK = () => {
  window.pack = (bytes) => { let text = ''; for (let i = 0; i < bytes.length; i += 32768) text += String.fromCharCode.apply(null, bytes.subarray(i, i + 32768)); return btoa(text); };
};

const FIRST = () => {
  const { S, E, Q, fit, go, step, sheets } = UC.app, density = Math.min(devicePixelRatio, 2);
  const frame = E.frame.bind(E); let painted = 0; E.frame = (...a) => { painted++; frame(...a); };
  window.scene = {
    names: sheets.map((s) => s.name),
    /* `scale` is how large it is drawn, up to 1; `detail` runs from 1, everything, to 2, fewest small things.
       Slow pictures up to now no longer count towards the flip-book, which the page would otherwise turn to by itself. */
    fine(scale, detail) {
      Object.assign(Q, { scale, cap: scale, slow: 0 }); Q.dt.length = 0;
      E.lod = detail; E.resize(fit.w * density * scale, fit.h * density * scale, density * scale * fit.unit);
    },
    /* a sheet as it stands when finished, so many seconds into its camera move */
    pose(sheet, seconds, { night = false, hold = true } = {}) {
      go(sheet);
      Object.assign(S, { phase: 'on', draw: 9, t: seconds, world: 9 + seconds, open: 1, idle: 0, hold, night });
      S.flip = E.boil = false; E.night = night ? 1 : 0; E.rule = 1.1; step(1 / 30);
    },
    plain() {}, /* leaves out what only the port has */
    step: (seconds) => step(seconds),
    paint: () => UC.app.paint(),
    painted: () => painted,
    picture() {
      const { gl } = E, a = new Uint8Array(E.W * E.H * 4);
      UC.app.paint(); gl.readPixels(0, 0, E.W, E.H, gl.RGBA, gl.UNSIGNED_BYTE, a);
      return { width: E.W, height: E.H, data: pack(a), triangles: E.stats.tris, strokes: E.stats.lines };
    },
    /* the engine asks how far away things are and hears back a little later: wait for that */
    async answered() {
      const { gl } = E, nap = () => new Promise((f) => setTimeout(f, 5));
      for (let i = 0; i < 4000 && E.asked && gl.getSyncParameter(E.asked.s, gl.SYNC_STATUS) !== gl.SIGNALED; i++) await nap();
      await nap();
    },
    finished() { const { gl } = E; gl.finish(); gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array(4)); },
    fault: () => E.gl.getError(),
    state: () => ({
      sheet: S.i, next: S.next, phase: S.phase, draw: S.draw, world: S.world, hold: S.hold, night: S.night, flip: S.flip,
      fly: S.fly, free: S.free, me: S.me && [S.me.x, S.me.y, S.me.z], yaw: S.look.ty, zoom: S.tz, sun: S.sun[0], turning: !!S.turn,
    }),
    /* to the end of a sheet drawing itself */
    hurry() { if (S.phase === 'in' && S.clock < 6) S.clock = 6; },
    look(angle) { S.look.ty += angle; },
    zoom(by) { S.tz *= by; },

    /* for motion.js: leaves nothing out, or hides things going by answers that come `late` frames after they could */
    hides(on, late) {
      const veiled = E.veiled.bind(E); let waited = 0;
      E.seeAll = !on; E.probe = () => 200; /* free flight at one speed, whatever lies ahead */
      E.veiled = function (eye) {
        if (this.asked && waited < late) { waited++; return this.veil && !this.seeAll ? this.veil.from(eye) : null; }
        waited = 0; return veiled(eye);
      };
    },
    begin(sheet, move) {
      S.keys.clear(); this.pose(sheet, 0, { hold: false });
      if (move === 'fly' || move === 'dash') Object.assign(S, { me: { ...sheets[sheet].pose(0) }, free: true, fly: true, vel: [0, 0, 0] });
      if (move === 'dash') S.keys.add('ShiftLeft');
    },
    advance(move, seconds) {
      S.idle = 0;
      if (move === 'look') S.look.ty = S.look.yaw += 0.05;
      if (move === 'whip') S.look.ty = S.look.yaw += 0.16;
      if (move === 'zoom') S.zoom = S.tz = Math.max(0.15, S.zoom * 0.9);
      step(seconds);
    },
  };
};

const PORT = () => {
  const { board, pace, names } = window.city, canvas = document.getElementById('page');
  const draw = board.draw.bind(board); let painted = 0, me = null;
  board.draw = () => { painted++; draw(); for (const f of window.waiting.splice(0)) f(); };
  window.scene = {
    names,
    fine(scale, detail) { Object.assign(pace, { scale, most: scale, spare: detail, stuck: 0 }); pace.times.length = 0; window.city.resize(); },
    pose(sheet, seconds, { night = false, hold = true } = {}) {
      board.night = night; board.boils = false; board.show(sheet, seconds, 9); board.holds = hold; board.step(1 / 30, 0, 0, 0, false);
    },
    plain() { board.flocks = false; },
    step: (seconds) => board.step(seconds, 0, 0, 0, false),
    paint: () => board.draw(),
    painted: () => painted,
    picture() {
      board.draw(); const { width, height } = canvas, pen = new OffscreenCanvas(width, height).getContext('2d', { willReadFrequently: true });
      pen.drawImage(canvas, 0, 0); const { data } = pen.getImageData(0, 0, width, height), a = new Uint8Array(data.length), row = width * 4;
      for (let y = 0; y < height; y++) a.set(data.subarray(y * row, (y + 1) * row), (height - 1 - y) * row);
      const [faces, strokes] = board.groups(); return { width, height, data: pack(a), triangles: faces * 128, strokes: strokes * 64 };
    },
    async answered() { await window.queue.onSubmittedWorkDone(); await new Promise((f) => setTimeout(f, 10)); },
    finished: () => window.queue.onSubmittedWorkDone(),
    fault: () => 0, /* WebGPU reports what is wrong by itself, on the console */
    state() {
      const { phase, drawn, time, yaw, zoom, sun, turning, free } = JSON.parse(board.state()), { sheet, next, holds, night, boils, flies } = board;
      return { sheet, next, phase, draw: drawn, world: time, hold: holds, night, flip: boils, fly: flies, free: !!free, me: free && free.slice(0, 3), yaw, zoom, sun, turning };
    },
    hurry() { if (this.state().phase === 'in') board.step(6, 0, 0, 0, false); },
    look: (angle) => board.look(angle, 0),
    zoom: (by) => board.zoom(by),
    hides(on, frames) { board.see_all(!on); window.late = frames; },
    begin(sheet, move) {
      this.pose(sheet, 0, { hold: false }); me = null;
      if (move === 'fly' || move === 'dash') { board.loosen(); me = JSON.parse(board.state()).free; }
    },
    advance(move, seconds) {
      board.touch();
      if (move === 'look') board.look(0.04, 0);
      if (move === 'whip') board.look(0.12, 0);
      if (move === 'zoom') board.zoom(0.9);
      if (me) { /* free flight at one speed, whatever lies ahead */
        const [,,, yaw, pitch] = me, go = (move === 'dash' ? 285 : 84) * seconds;
        me[0] += Math.sin(yaw) * Math.cos(pitch) * go; me[1] += Math.sin(pitch) * go; me[2] += Math.cos(yaw) * Math.cos(pitch) * go;
        board.place(...me);
      }
      this.step(seconds);
    },
  };
};
/* Before the page's own scripts: keeps hold of the queue, and can hold back answers for so many frames. */
const LISTEN = () => {
  window.waiting = []; window.late = 0;
  if (!window.GPUQueue) return;
  const { submit } = GPUQueue.prototype, { mapAsync } = GPUBuffer.prototype, { requestDevice } = GPUAdapter.prototype;
  GPUAdapter.prototype.requestDevice = async function (...a) { window.device = await requestDevice.apply(this, a); return window.device; };
  GPUQueue.prototype.submit = function (...a) { window.queue = this; return submit.apply(this, a); };
  GPUBuffer.prototype.mapAsync = async function (...a) { await mapAsync.apply(this, a); for (let i = 0; i < window.late; i++) await new Promise((f) => { window.waiting.push(f); }); };
};

module.exports = { PACK, FIRST, PORT, LISTEN };
