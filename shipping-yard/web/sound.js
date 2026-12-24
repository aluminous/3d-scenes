// The sound of the place, made from noise and sine waves: wind in leaves,
// insects, a few birds, rain, doors on dry hinges.
export class Ambience {
  constructor() {
    const c = (this.c = new (window.AudioContext || window.webkitAudioContext)());
    this.out = c.createGain();
    this.out.gain.value = 0;
    const lim = c.createDynamicsCompressor();
    this.out.connect(lim).connect(c.destination);

    const n = c.sampleRate * 4;
    this.noise = c.createBuffer(2, n, c.sampleRate);
    for (let k = 0; k < 2; k++) {
      const d = this.noise.getChannelData(k);
      let b0 = 0, b1 = 0, b2 = 0;
      for (let i = 0; i < n; i++) { // pink-ish
        const w = Math.random() * 2 - 1;
        b0 = 0.99765 * b0 + w * 0.099; b1 = 0.963 * b1 + w * 0.2965; b2 = 0.57 * b2 + w * 1.0527;
        d[i] = (b0 + b1 + b2 + w * 0.1848) * 0.16;
      }
    }
    // small room made of steel and leaves
    const len = c.sampleRate * 1.8, ir = c.createBuffer(2, len, c.sampleRate);
    for (let k = 0; k < 2; k++) {
      const d = ir.getChannelData(k);
      for (let i = 0; i < len; i++) d[i] = (Math.random() * 2 - 1) * Math.pow(1 - i / len, 3.2);
    }
    this.verb = c.createConvolver();
    this.verb.buffer = ir;
    const wet = c.createGain();
    wet.gain.value = 0.22;
    this.verb.connect(wet).connect(this.out);

    this.wind = this.bed("bandpass", 420, 0.5, 0.0);
    this.leaves = this.bed("highpass", 2600, 0.4, 0.0);
    this.rain = this.bed("highpass", 900, 0.3, 0.0);
    this.drum = this.bed("bandpass", 260, 0.8, 0.0);
    this.bugs = [this.cicada(4650, 47, -0.5), this.cicada(5230, 61, 0.55), this.cicada(3980, 38, 0.1)];
    this.air = [0.5, 0, 0, 0];
    this.next = 0;
    this.on = false;
  }
  bed(type, f, q, g) {
    const c = this.c, s = c.createBufferSource(), fl = c.createBiquadFilter(), a = c.createGain();
    s.buffer = this.noise; s.loop = true; s.playbackRate.value = 0.85 + Math.random() * 0.3;
    fl.type = type; fl.frequency.value = f; fl.Q.value = q; a.gain.value = g;
    s.connect(fl).connect(a).connect(this.out);
    s.start(0, Math.random() * 3);
    return { g: a.gain, f: fl.frequency };
  }
  cicada(f, rate, pan) {
    const c = this.c, o = c.createOscillator(), am = c.createOscillator(), d = c.createGain(), a = c.createGain(), p = c.createStereoPanner();
    o.type = "triangle"; o.frequency.value = f; am.frequency.value = rate; d.gain.value = 0; a.gain.value = 0; p.pan.value = pan;
    const depth = c.createGain();
    depth.gain.value = 0.5;
    am.connect(depth).connect(d.gain);
    o.connect(d).connect(a).connect(p).connect(this.out);
    o.start(); am.start();
    return a.gain;
  }
  toggle(on) {
    this.on = on;
    if (on) this.c.resume();
    this.out.gain.setTargetAtTime(on ? 0.85 : 0, this.c.currentTime, on ? 0.8 : 0.15);
    if (!on) setTimeout(() => { if (!this.on) this.c.suspend(); }, 900);
  }
  /** wind, rain, night, shelter in 0..1; call a few times a second. */
  update(air) {
    if (!this.on) return;
    const [wind, rain, night, roof] = (this.air = air), t = this.c.currentTime;
    const gust = 0.6 + 0.4 * Math.sin(t * 0.55) * Math.sin(t * 0.21 + 1);
    this.wind.g.setTargetAtTime(wind * 0.34 * gust * (1 - 0.5 * roof), t, 0.7);
    this.wind.f.setTargetAtTime(260 + 420 * wind * gust, t, 0.9);
    this.leaves.g.setTargetAtTime(wind * wind * 0.22 * gust * (1 - 0.6 * roof), t, 0.6);
    this.rain.g.setTargetAtTime(rain * 0.42 * (1 - 0.55 * roof), t, 0.8);
    this.drum.g.setTargetAtTime(rain * (0.12 + 0.75 * roof), t, 0.5);
    const swell = (k) => Math.max(0, Math.sin(t * (0.13 + 0.05 * k) + k * 2.1));
    this.bugs.forEach((g, k) => g.setTargetAtTime((night > 0.5 ? 0.010 : 0.0065) * swell(k) * (1 - rain) * (1 - 0.4 * roof), t, 0.9));
    if (t > this.next) {
      this.next = t + (rain > 0.4 ? 7 : 1.6) + Math.random() * (night > 0.5 ? 5 : 4);
      if (rain < 0.7) night > 0.5 ? this.frog() : Math.random() < 0.72 ? this.bird() : this.whistle();
    }
  }
  tone(type, t0, dur, env, freq, pan, vol) {
    const c = this.c, o = c.createOscillator(), a = c.createGain(), p = c.createStereoPanner();
    o.type = type; p.pan.value = pan; a.gain.value = 0;
    freq(o.frequency, t0); env(a.gain, t0, vol);
    o.connect(a).connect(p); p.connect(this.out); p.connect(this.verb);
    o.start(t0); o.stop(t0 + dur + 0.05);
  }
  bird() {
    const t = this.c.currentTime + 0.05, base = 2300 + Math.random() * 1900, n = 2 + (Math.random() * 6 | 0), pan = Math.random() * 1.6 - 0.8, far = 0.012 + Math.random() * 0.030, gap = 0.09 + Math.random() * 0.1;
    for (let i = 0; i < n; i++) {
      const s = t + i * gap, f = base * (1 + 0.12 * Math.sin(i * 1.7));
      this.tone("sine", s, 0.09, (g, a, v) => { g.setValueAtTime(0, a); g.linearRampToValueAtTime(v, a + 0.012); g.exponentialRampToValueAtTime(0.0001, a + 0.085); },
        (q, a) => { q.setValueAtTime(f * 1.25, a); q.exponentialRampToValueAtTime(f * 0.86, a + 0.075); }, pan, far);
    }
  }
  whistle() {
    const t = this.c.currentTime + 0.05, f = 1250 + Math.random() * 700, pan = Math.random() * 1.6 - 0.8;
    [[1, 0, 0.32], [1.26, 0.4, 0.5]].forEach(([k, d, len]) => this.tone("sine", t + d, len, (g, a, v) => { g.setValueAtTime(0, a); g.linearRampToValueAtTime(v, a + 0.06); g.linearRampToValueAtTime(0, a + len); },
      (q, a) => { q.setValueAtTime(f * k * 0.96, a); q.linearRampToValueAtTime(f * k, a + 0.1); q.linearRampToValueAtTime(f * k * 0.93, a + len); }, pan, 0.022));
  }
  frog() {
    const t = this.c.currentTime + 0.05, f = 480 + Math.random() * 500, n = 1 + (Math.random() * 4 | 0), pan = Math.random() * 1.6 - 0.8;
    for (let i = 0; i < n; i++) this.tone("triangle", t + i * 0.27, 0.13, (g, a, v) => { g.setValueAtTime(0, a); g.linearRampToValueAtTime(v, a + 0.015); g.exponentialRampToValueAtTime(0.0001, a + 0.12); },
      (q, a) => { q.setValueAtTime(f, a); q.linearRampToValueAtTime(f * 1.5, a + 0.1); }, pan, 0.030);
  }
  rustle() {
    if (!this.on) return;
    const c = this.c, t = c.currentTime, s = c.createBufferSource(), f = c.createBiquadFilter(), g = c.createGain();
    s.buffer = this.noise; f.type = "bandpass"; f.frequency.value = 3400 + Math.random() * 1800; f.Q.value = 0.6;
    g.gain.setValueAtTime(0, t);
    for (let i = 0; i < 5; i++) { g.gain.linearRampToValueAtTime(0.30 * (1 - i / 6) * (0.5 + Math.random() * 0.5), t + 0.03 + i * 0.09); g.gain.linearRampToValueAtTime(0.04, t + 0.08 + i * 0.09); }
    g.gain.linearRampToValueAtTime(0, t + 0.7);
    s.connect(f).connect(g).connect(this.out);
    s.start(t, Math.random() * 2, 0.8);
  }
  door() {
    if (!this.on) return;
    const c = this.c, t = c.currentTime, o = c.createOscillator(), f = c.createBiquadFilter(), g = c.createGain();
    o.type = "sawtooth"; f.type = "bandpass"; f.Q.value = 9;
    o.frequency.setValueAtTime(70, t); f.frequency.setValueAtTime(520, t); g.gain.setValueAtTime(0, t);
    for (let i = 1; i < 16; i++) {
      o.frequency.linearRampToValueAtTime(60 + 55 * Math.random() + 40 * Math.sin(i * 0.4), t + i * 0.1);
      f.frequency.linearRampToValueAtTime(480 + 700 * Math.random(), t + i * 0.1);
      g.gain.linearRampToValueAtTime(0.10 * Math.sin(i / 16 * Math.PI) * (0.35 + 0.65 * Math.random()), t + i * 0.1);
    }
    g.gain.linearRampToValueAtTime(0, t + 1.65);
    o.connect(f).connect(g); g.connect(this.out); g.connect(this.verb);
    o.start(t); o.stop(t + 1.7);
    this.tone("sine", t + 0.02, 0.5, (q, a) => { q.setValueAtTime(0.25, a); q.exponentialRampToValueAtTime(0.0001, a + 0.45); }, (q, a) => { q.setValueAtTime(96, a); q.exponentialRampToValueAtTime(52, a + 0.3); }, 0, 1);
  }
}
