// Reads how the phone moves. What the water makes of it is worked out in the scene.

const G = 9.81;
const FLAG = 'cube-of-sea-motion';

// Safari on iPhone and iPad reports acceleration with the opposite sign to every other browser
const APPLE = /iP(hone|ad|od)/.test(navigator.userAgent) || (/Macintosh/.test(navigator.userAgent) && navigator.maxTouchPoints > 1);

const store = {
  get: () => { try { return sessionStorage.getItem(FLAG); } catch { return null; } },
  set: (v) => { try { v ? sessionStorage.setItem(FLAG, v) : sessionStorage.removeItem(FLAG); } catch { /* private window */ } },
};

export class Motion {
  /**
   * @param onChange called with 'hidden' | 'offered' | 'again' | 'asking' | 'on' | 'refused' | 'missing'
   * @param sea gives the scene to tell about it
   */
  constructor(onChange, sea) {
    this.onChange = onChange;
    this.sea = sea;
    this.state = 'hidden';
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
    this.#deaf();
    this.#go('offered');
  }

  async #listen() {
    this.heard = false;
    this.last = 0;
    this.predicted = null;
    this.sign = APPLE ? 1 : -1; // the likely one, until the orientation sensor has settled it
    this.votes = 0;
    addEventListener('devicemotion', this.onMotion);
    addEventListener('deviceorientation', this.onOrientation);
    await new Promise((r) => setTimeout(r, 1200));
    if (this.heard) return this.#go('on');
    this.#deaf();
    this.#go('missing');
  }
  #deaf() {
    removeEventListener('devicemotion', this.onMotion);
    removeEventListener('deviceorientation', this.onOrientation);
    this.sea()?.rest();
    store.set(null);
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
        this.sea()?.rest(); // what was felt so far was upside down
      }
    }
    const s = this.sign / G;
    this.#feel(a.x * s, a.y * s, a.z * s);
  }

  #feel(x, y, z) {
    const now = performance.now();
    const dt = Math.min(Math.max((now - (this.at || now - 16)) / 1000, 0.004), 0.1);
    this.at = now;
    this.heard = true;
    // Turn with the screen
    const turn = ((screen.orientation?.angle ?? window.orientation ?? 0) * Math.PI) / 180;
    this.sea()?.feel(x * Math.cos(turn) - y * Math.sin(turn), x * Math.sin(turn) + y * Math.cos(turn), z, dt);
  }
}
