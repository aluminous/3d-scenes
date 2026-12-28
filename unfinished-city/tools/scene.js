'use strict';
/* ---------------------------------------------------------------------------
   scene.js : handles by which the tools work the page
   HANDLES runs in the page once its city stands, and leaves window.scene there.
--------------------------------------------------------------------------- */

/* Pictures come back as text, bottom row first. */
const PACK = () => {
  window.pack = (bytes) => { let text = ''; for (let i = 0; i < bytes.length; i += 32768) text += String.fromCharCode.apply(null, bytes.subarray(i, i + 32768)); return btoa(text); };
};

const HANDLES = () => {
  const { board, pace, names } = window.city, canvas = document.getElementById('page');
  const draw = board.draw.bind(board); let painted = 0, me = null;
  board.draw = () => { painted++; draw(); for (const f of window.waiting.splice(0)) f(); };
  window.scene = {
    names,
    /* `scale` is how large it is drawn, up to 1; `detail` runs from 1, everything, to 2, fewest small things */
    fine(scale, detail) { Object.assign(pace, { scale, most: scale, spare: detail, stuck: 0 }); pace.times.length = 0; window.city.resize(); },
    /* a sheet as it stands when finished, so many seconds into its camera move */
    pose(sheet, seconds, { night = false, hold = true } = {}) {
      board.night = night; board.boils = false; board.show(sheet, seconds, 9); board.holds = hold; board.step(1 / 30, 0, 0, 0, false);
    },
    step: (seconds) => board.step(seconds, 0, 0, 0, false),
    paint: () => board.draw(),
    painted: () => painted,
    picture() {
      board.draw(); const { width, height } = canvas, pen = new OffscreenCanvas(width, height).getContext('2d', { willReadFrequently: true });
      pen.drawImage(canvas, 0, 0); const { data } = pen.getImageData(0, 0, width, height), a = new Uint8Array(data.length), row = width * 4;
      for (let y = 0; y < height; y++) a.set(data.subarray(y * row, (y + 1) * row), (height - 1 - y) * row);
      const [faces, strokes] = board.groups(); return { width, height, data: pack(a), triangles: faces * 128, strokes: strokes * 64 };
    },
    /* the engine asks how far away things are and hears back a little later: wait for that */
    async answered() { await window.queue.onSubmittedWorkDone(); await new Promise((f) => setTimeout(f, 10)); },
    state() {
      const { phase, drawn, time, yaw, zoom, sun, turning, free } = JSON.parse(board.state()), { sheet, next, holds, night, boils, flies } = board;
      return { sheet, next, phase, draw: drawn, world: time, hold: holds, night, flip: boils, fly: flies, free: !!free, me: free && free.slice(0, 3), yaw, zoom, sun, turning };
    },
    /* to the end of a sheet drawing itself */
    hurry() { if (this.state().phase === 'in') board.step(6, 0, 0, 0, false); },
    look: (angle) => board.look(angle, 0),
    zoom: (by) => board.zoom(by),
    /* for motion.js: leaves nothing out, or hides things going by answers that come so many frames after they could */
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

module.exports = { PACK, HANDLES, LISTEN };
