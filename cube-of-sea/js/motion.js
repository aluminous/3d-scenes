// The phone's sense of gravity, as a sideways pull on the water.
//
// Side to side the scene stays true to the real world: roll the phone and the water stays level.
// Nobody holds a phone at the same angle for long, so forwards and backwards it only feels the
// change from how the phone has been held during the last few seconds.

import { clamp, ease, mix } from './math.js';

const G = 9.81;
const FLAG = 'cube-of-sea-motion';
const MOST = 0.25; // strongest pull, as a share of gravity

// Safari on iPhone and iPad reports acceleration with the opposite sign to every other browser
const APPLE = /iP(hone|ad|od)/.test(navigator.userAgent) || (/Macintosh/.test(navigator.userAgent) && navigator.maxTouchPoints > 1);

const store = {
  get: () => { try { return sessionStorage.getItem(FLAG); } catch { return null; } },
  set: (v) => { try { v ? sessionStorage.setItem(FLAG, v) : sessionStorage.removeItem(FLAG); } catch { /* private window */ } },
};

export class Motion {
  /** @param onChange called with 'hidden' | 'offered' | 'again' | 'asking' | 'on' | 'refused' | 'missing' */
  constructor(onChange) {
    this.onChange = onChange;
    this.state = 'hidden';
    this.pull = [0, 0]; // to the right of the screen, towards the viewer; in units of gravity
    this.jolt = 0; // a sharp shake since the last look, 0..1
    this.onMotion = (e) => this.#motion(e);
    this.onOrientation = (e) => this.#orientation(e);
  }

  #go(state) {
    this.state = state;
    this.onChange(state);
  }

  /** Works out whether to offer the button at all. */
  async prepare() {
    const touch = matchMedia('(pointer: coarse)').matches && navigator.maxTouchPoints > 0;
    if (!touch || typeof DeviceMotionEvent === 'undefined') return;
    if (window.claude?.use) {
      this.permissions = await window.claude.use('permissions').catch(() => null);
      const state = await Promise.resolve(this.permissions?.state?.('motion')).catch(() => null);
      if (state === 'unavailable') return; // as in the Claude app, which keeps motion to itself
      if (state === 'denied') store.set(null);
    }
    // Agreeing to the first question reloads the page: carry on where that left off
    if (!store.get()) return this.#go('offered');
    if (typeof DeviceMotionEvent.requestPermission === 'function') return this.#go('again'); // the browser asks too, and wants a tap for it
    await this.#listen();
  }

  /** Call from a tap. */
  async start() {
    this.#go('asking');
    try {
      if (this.permissions?.request) {
        store.set('1');
        const answer = await this.permissions.request(['motion']);
        const said = typeof answer === 'string' ? answer : answer?.motion ?? answer;
        if (said === false || said === 'denied') throw new Error('refused');
      }
      if (typeof DeviceMotionEvent.requestPermission === 'function' && (await DeviceMotionEvent.requestPermission()) !== 'granted') throw new Error('refused');
    } catch {
      store.set(null);
      return this.#go('refused');
    }
    await this.#listen();
  }

  stop() {
    removeEventListener('devicemotion', this.onMotion);
    removeEventListener('deviceorientation', this.onOrientation);
    this.pull = [0, 0];
    store.set(null);
    this.#go('offered');
  }

  async #listen() {
    this.heard = 0;
    this.base = null;
    this.last = 0;
    this.slow = null;
    this.predicted = null;
    this.sign = APPLE ? 1 : -1; // the likely one, until the orientation sensor has settled it
    this.votes = 0;
    addEventListener('devicemotion', this.onMotion);
    addEventListener('deviceorientation', this.onOrientation);
    await new Promise((r) => setTimeout(r, 1200));
    if (this.heard) return this.#go('on');
    removeEventListener('devicemotion', this.onMotion);
    removeEventListener('deviceorientation', this.onOrientation);
    store.set(null);
    this.#go('missing');
  }

  #orientation({ beta, gamma }) {
    if (beta === null || gamma === null || beta === undefined) return;
    const b = (beta * Math.PI) / 180, c = (gamma * Math.PI) / 180;
    // Which way is down, seen from the phone (x right, y up along the screen, z out of it)
    this.predicted = [Math.cos(b) * Math.sin(c), -Math.sin(b), -Math.cos(b) * Math.cos(c)];
    // No accelerometer events at all: make do with orientation
    if (performance.now() - this.last > 400) this.#feel(...this.predicted);
  }

  #motion({ accelerationIncludingGravity: a }) {
    if (!a || a.x === null || a.x === undefined) return;
    this.last = performance.now();
    if (this.predicted && Math.abs(this.votes) < 12) {
      const dot = a.x * this.predicted[0] + a.y * this.predicted[1] + a.z * this.predicted[2];
      if (Math.abs(dot) > 0.6 * G) this.votes += Math.sign(dot);
      if (Math.abs(this.votes) > 4 && this.sign !== Math.sign(this.votes)) {
        this.sign = Math.sign(this.votes);
        this.base = this.slow = null; // what was felt so far was upside down
      }
    }
    const s = this.sign / G;
    this.#feel(a.x * s, a.y * s, a.z * s);
  }

  /** Takes the pull that the phone feels, in units of gravity: at rest, straight down. */
  #feel(x, y, z) {
    const now = performance.now();
    const dt = clamp((now - (this.at || now - 16)) / 1000, 0.004, 0.1);
    this.at = now;
    this.heard++;
    // Turn with the screen
    const turn = ((screen.orientation?.angle ?? window.orientation ?? 0) * Math.PI) / 180;
    const right = x * Math.cos(turn) - y * Math.sin(turn);
    const up = x * Math.sin(turn) + y * Math.cos(turn);

    if (!this.slow) this.slow = [right, up, z];
    const quick = Math.hypot(right - this.slow[0], up - this.slow[1], z - this.slow[2]);
    this.slow = this.slow.map((v, i) => mix(v, [right, up, z][i], ease(dt, 0.35)));
    this.jolt = Math.max(this.jolt, clamp((quick - 0.7) / 1.6));

    const pitch = Math.atan2(-up, -z);
    if (this.base === null) this.base = pitch;
    let lean = pitch - this.base;
    lean -= 2 * Math.PI * Math.round(lean / (2 * Math.PI));
    this.base += lean * ease(dt, 7);
    const near = Math.sin(clamp(lean, -1.4, 1.4)) * Math.min(Math.hypot(up, z), 2);

    // Gentle angles come through as they are, big ones and shakes level off
    const l = Math.hypot(right, near);
    const f = l > 1e-4 ? (MOST * Math.tanh(l / MOST)) / l : 0;
    const k = ease(dt, 0.05);
    this.pull = [mix(this.pull[0], right * f, k), mix(this.pull[1], near * f, k)];
  }
}
