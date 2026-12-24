// The sound of the cove, made on the spot from filtered noise: distant surf, waves running up the
// sand, wind in the leaves and the crackle of the camp fire. Nothing is recorded or downloaded.

const FIRE = [0.1, 11.4]; // where the camp fire stands in the scene, x and z

// Seconds of noise that loops without a seam. `red` leans towards the low end: 0 white, 1 pink, 2 brown.
function noise(ctx, seconds, red) {
  const n = Math.floor(seconds * ctx.sampleRate), fade = Math.floor(ctx.sampleRate * 0.2);
  const buf = ctx.createBuffer(2, n, ctx.sampleRate);
  for (let c = 0; c < 2; c++) {
    const raw = new Float32Array(n + fade);
    let a = 0, b = 0, d = 0, low = 0;
    for (let i = 0; i < raw.length; i++) {
      const w = Math.random() * 2 - 1;
      if (red === 0) raw[i] = w * 0.5;
      else if (red === 1) {
        a = 0.99765 * a + w * 0.099046; b = 0.963 * b + w * 0.2965164; d = 0.57 * d + w * 1.0526913;
        raw[i] = (a + b + d + w * 0.1848) * 0.11;
      } else { low = low * 0.996 + w * 0.06; raw[i] = low; }
    }
    const out = buf.getChannelData(c);
    for (let i = 0; i < n; i++) {
      const k = i < fade ? i / fade : 1;
      out[i] = i < fade ? raw[i] * Math.sqrt(k) + raw[n + i] * Math.sqrt(1 - k) : raw[i];
    }
  }
  return buf;
}

// Build every layer into `ctx`, which may also be an OfflineAudioContext.
export function layers(ctx) {
  const master = ctx.createGain(), limit = ctx.createDynamicsCompressor();
  limit.threshold.value = -18; limit.knee.value = 18; limit.ratio.value = 8;
  master.connect(limit).connect(ctx.destination);
  const beds = [noise(ctx, 5, 0), noise(ctx, 7, 1), noise(ctx, 9, 2)];
  const filter = (type, f, q = 0.7) => { const x = ctx.createBiquadFilter(); x.type = type; x.frequency.value = f; x.Q.value = q; return x; };
  // No two parts play a bed at the same speed: copies running in step would ring like a pipe.
  const play = (bed, speed) => { const src = ctx.createBufferSource(); src.buffer = beds[bed]; src.loop = true; src.playbackRate.value = speed; return src; };
  const layer = (bed, speed, ...chain) => {
    const src = play(bed, speed), g = ctx.createGain();
    g.gain.value = 0;
    let at = src; for (const x of chain) at = at.connect(x);
    at.connect(g).connect(master); src.start(0, Math.random() * 3);
    return g.gain;
  };
  const gust = filter('bandpass', 420, 0.9);
  const roar = layer(1, 1, filter('highpass', 70), filter('lowpass', 620, 0.5)), wind = layer(1, 0.74, gust);
  const leaves = layer(0, 1, filter('highpass', 2800), filter('lowpass', 9000)), embers = layer(2, 1, filter('bandpass', 170, 0.5));

  // One wave: a low rush that opens up as it rises, the crash, then foam hissing up the sand and draining away.
  const wave = (at, size, near, pan) => {
    const rise = 1.8 + Math.random() * 1.4, fall = 4 + Math.random() * 2.5;
    const p = ctx.createStereoPanner(); p.pan.value = pan; p.connect(master);
    const part = (bed, chain, start, up, down, level) => {
      const src = play(bed, 0.8 + Math.random() * 0.4), g = ctx.createGain(), end = start + up + down;
      g.gain.setValueAtTime(0, start);
      g.gain.linearRampToValueAtTime(level * 0.02, start + 0.15);
      g.gain.exponentialRampToValueAtTime(level, start + up);
      g.gain.exponentialRampToValueAtTime(level * 0.02, end);
      g.gain.linearRampToValueAtTime(0, end + 0.3);
      let to = src; for (const x of chain) to = to.connect(x);
      to.connect(g).connect(p); src.start(start, Math.random() * 4); src.stop(end + 0.35);
      return src;
    };
    const rush = filter('bandpass', 240, 0.4);
    rush.frequency.setValueAtTime(240, at);
    rush.frequency.exponentialRampToValueAtTime(1300, at + rise);
    rush.frequency.exponentialRampToValueAtTime(380, at + rise + fall);
    part(1, [rush], at, rise, fall, 1.25 * size);
    part(0, [filter('bandpass', 1500, 0.4)], at + rise * 0.5, rise * 0.5, 2.4, 0.13 * size);
    part(0, [filter('highpass', 2400), filter('lowpass', 8500)], at + rise * 0.8, 1, fall + 1.5, 0.15 * size * near).onended = () => p.disconnect();
  };
  const crack = (at, level) => {
    const src = ctx.createBufferSource(), g = ctx.createGain(), long = 0.004 + Math.random() * 0.018;
    src.buffer = beds[0];
    g.gain.setValueAtTime(level, at); g.gain.exponentialRampToValueAtTime(0.0001, at + long);
    src.connect(filter('bandpass', 1300 + Math.random() * 3600, 1.4)).connect(g).connect(master);
    src.start(at, Math.random() * 4, long + 0.01);
  };
  return { master, roar, wind, leaves, embers, gust, wave, crack };
}

export class Sound {
  on = false;
  #ctx = null; #l = null; #wave = 0; #crack = 0;

  // Has to be called from a click. Resolves to whether sound is on now.
  async toggle() {
    if (!this.#ctx) {
      this.#ctx = new AudioContext();
      this.#l = layers(this.#ctx);
      this.#l.master.gain.value = 0;
    }
    if (!this.on) await this.#ctx.resume();
    this.on = !this.on;
    const g = this.#l.master.gain, t = this.#ctx.currentTime;
    g.cancelScheduledValues(t); g.setTargetAtTime(this.on ? 1.5 : 0, t, this.on ? 0.5 : 0.12);
    if (!this.on) setTimeout(() => this.on || this.#ctx.suspend(), 700);
    return this.on;
  }

  hush(quiet) { if (this.on) quiet ? this.#ctx.suspend() : this.#ctx.resume(); }

  // Follow the visitor and the weather. Call a few times a second.
  update([x, , z, yaw], { wind, swell }, burning) {
    if (!this.on || this.#ctx.state !== 'running') return;
    const l = this.#l, t = this.#ctx.currentTime, to = (p, v, s = 0.5) => p.setTargetAtTime(v, t, s);
    const near = 1 / (1 + Math.max(0, z + 2) / 16), size = 0.35 + 0.65 * Math.min(1.5, swell);
    const puff = 0.7 + 0.3 * Math.sin(t * 0.37) * Math.sin(t * 0.21 + 1) + 0.25 * Math.sin(t * 0.83 + 2) * Math.sin(t * 0.13);
    const blow = (wind / 10) ** 1.5 * puff;
    to(l.roar, (0.12 + 0.15 * near) * size * (0.85 + 0.15 * Math.sin(t * 0.5)));
    to(l.wind, blow * 0.42); to(l.gust.frequency, 300 + 420 * Math.min(1.4, blow));
    to(l.leaves, blow * 0.10 * (z > 6 ? 1 : 0.4));
    const d = Math.hypot(x - FIRE[0], z - FIRE[1]), warm = burning ? 1 / (1 + (d / 2.6) ** 2) : 0;
    to(l.embers, warm * 0.13);
    if (t > this.#wave) {
      // breakers lie out to sea, straight ahead at yaw 0
      const side = Math.max(-0.8, Math.min(0.8, -Math.sin(yaw) * 0.7 + (Math.random() - 0.5) * 0.7));
      l.wave(t + 0.05, size * (0.25 + 0.75 * near) * (0.6 + 0.4 * Math.random()), near, side);
      this.#wave = t + 3.4 + Math.random() * 2.8;
    }
    if (warm > 0.02 && t > this.#crack) {
      const n = 1 + Math.floor(Math.random() * 4);
      for (let i = 0; i < n; i++) l.crack(t + 0.02 + Math.random() * 0.25, warm * (0.10 + 0.9 * Math.random() ** 4));
      this.#crack = t + 0.1 + Math.random() * 0.35;
    }
  }
}
