// Everything you hear is synthesised: wind, rain, drips, water, birds, crickets, thunder.

const between = (a, b) => a + Math.random() * (b - a);

export class Sound {
  constructor() {
    this.on = false;
  }

  /** Browsers allow sound only after a click, so everything is set up on the first one. */
  toggle() {
    if (!this.context) this.#start();
    this.on = !this.on;
    clearTimeout(this.resting);
    if (this.on) this.context.resume();
    else this.resting = setTimeout(() => this.context.suspend(), 3000); // when it has faded, to save power
    this.master.gain.setTargetAtTime(this.on ? 0.8 : 0, this.context.currentTime, 0.4);
    return this.on;
  }

  #start() {
    const c = (this.context = new (window.AudioContext || window.webkitAudioContext)());
    this.master = this.#gain(0);
    this.master.connect(c.createDynamicsCompressor()).connect(c.destination);
    this.noise = this.#makeNoise();
    this.wind = this.#layer("bandpass", 420, 0.6);
    this.leaves = this.#layer("highpass", 2600, 0.4);
    this.rain = this.#layer("highpass", 1100, 0.3);
    this.lapping = this.#layer("lowpass", 520, 0.8);
    this.howl = this.#layer("bandpass", 620, 9);
    this.crickets = this.#makeCrickets();
    this.nextDrip = 0;
    this.nextBird = 0;
  }

  /** Five seconds of rumbling noise in stereo, the raw material of wind, rain, water and thunder. */
  #makeNoise() {
    const c = this.context;
    const buffer = c.createBuffer(2, c.sampleRate * 5, c.sampleRate);
    for (let channel = 0; channel < 2; channel++) {
      const data = buffer.getChannelData(channel);
      let low = 0;
      for (let i = 0; i < data.length; i++) {
        const white = Math.random() * 2 - 1;
        low = 0.97 * low + 0.03 * white;
        data[i] = low * 3.2 + white * 0.18;
      }
    }
    return buffer;
  }

  #gain(value) {
    const node = this.context.createGain();
    node.gain.value = value;
    return node;
  }

  /** Endless noise through a filter, silent at first. */
  #layer(type, frequency, q) {
    const c = this.context;
    const source = c.createBufferSource();
    source.buffer = this.noise;
    source.loop = true;
    source.playbackRate.value = between(0.9, 1.1);
    const filter = c.createBiquadFilter();
    filter.type = type;
    filter.frequency.value = frequency;
    filter.Q.value = q;
    const volume = this.#gain(0);
    source.connect(filter).connect(volume).connect(this.master);
    source.start(0, between(0, 4));
    return { filter, gain: volume.gain };
  }

  /** A high tone, chopped quickly into a rasp and slowly into chirps. */
  #makeCrickets() {
    const c = this.context;
    const oscillator = (type, frequency) => {
      const o = c.createOscillator();
      o.type = type;
      o.frequency.value = frequency;
      o.start();
      return o;
    };
    const [rasp, gate, volume] = [this.#gain(0.5), this.#gain(0.5), this.#gain(0)];
    oscillator("square", 31).connect(this.#gain(0.5)).connect(rasp.gain);
    oscillator("sine", 1.3).connect(this.#gain(0.5)).connect(gate.gain);
    oscillator("triangle", 4350).connect(rasp).connect(gate).connect(volume).connect(this.master);
    return volume.gain;
  }

  #panner() {
    const p = this.context.createStereoPanner();
    p.pan.value = between(-0.9, 0.9);
    return p;
  }

  #chirp() {
    const c = this.context;
    const start = c.currentTime + 0.02;
    const [oscillator, volume] = [c.createOscillator(), this.#gain(0)];
    oscillator.connect(volume).connect(this.#panner()).connect(this.master);
    const pitch = between(2200, 4800);
    const notes = Math.floor(between(2, 8));
    const loud = between(0.012, 0.042);
    const length = between(0.07, 0.16);
    const slide = Math.random() < 0.5 ? 1.35 : 0.72;
    for (let i = 0; i < notes; i++) {
      const t = start + i * length * 1.45;
      oscillator.frequency.setValueAtTime(pitch * (1 + (i % 2) * 0.12), t);
      oscillator.frequency.exponentialRampToValueAtTime(pitch * slide, t + length);
      volume.gain.setValueAtTime(0, t);
      volume.gain.linearRampToValueAtTime(loud, t + length * 0.25);
      volume.gain.linearRampToValueAtTime(0, t + length);
    }
    oscillator.start(start);
    oscillator.stop(start + notes * length * 1.5 + 0.2);
  }

  #drip(loud) {
    const c = this.context;
    const start = c.currentTime + between(0, 0.05);
    const [oscillator, volume] = [c.createOscillator(), this.#gain(0)];
    const pitch = between(700, 2200);
    oscillator.frequency.setValueAtTime(pitch, start);
    oscillator.frequency.exponentialRampToValueAtTime(pitch * between(1.5, 2.2), start + 0.035);
    volume.gain.setValueAtTime(0, start);
    volume.gain.linearRampToValueAtTime(loud * between(0.3, 1), start + 0.004);
    volume.gain.exponentialRampToValueAtTime(1e-4, start + between(0.05, 0.1));
    oscillator.connect(volume).connect(this.#panner()).connect(this.master);
    oscillator.start(start);
    oscillator.stop(start + 0.12);
  }

  /** `delay`: seconds until the sound arrives. `near`: 0 for a far rumble, 1 for a crack overhead. */
  thunder(delay, near) {
    if (!this.on) return;
    const c = this.context;
    const start = c.currentTime + delay;
    const source = c.createBufferSource();
    source.buffer = this.noise;
    source.playbackRate.value = 0.45;
    const filter = c.createBiquadFilter();
    filter.type = "lowpass";
    filter.frequency.setValueAtTime(500 + near * 2200, start);
    filter.frequency.exponentialRampToValueAtTime(70, start + 3.5);
    const volume = this.#gain(0);
    volume.gain.setValueAtTime(0, start);
    volume.gain.linearRampToValueAtTime(0.9 + near, start + 0.04);
    for (let i = 1; i < 7; i++) {
      const roll = between(0.35, 0.95) * Math.exp(-i * 0.45) * (1 + near);
      volume.gain.linearRampToValueAtTime(roll, start + i * 0.55);
    }
    volume.gain.linearRampToValueAtTime(0, start + 5.5);
    source.connect(filter).connect(volume).connect(this.master);
    source.start(start, Math.random());
    source.stop(start + 6);
  }

  /** Follow the scene; `mix` is `SoundMix` from the forest. */
  update(mix) {
    const now = this.context.currentTime;
    const towards = (param, value) => param.setTargetAtTime(value, now, 0.35);
    const wind = mix.wind * (0.55 + 0.7 * mix.gust);
    towards(this.wind.gain, 0.05 + wind * 0.34);
    towards(this.wind.filter.frequency, 260 + wind * 420);
    towards(this.leaves.gain, wind * 0.075);
    const gale = Math.max(0, mix.wind - 0.85) * mix.gust; // a gale finds its note between the trunks
    towards(this.howl.gain, gale * 0.55);
    towards(this.howl.filter.frequency, 430 + gale * 520);
    towards(this.rain.gain, mix.rain * 0.34);
    towards(this.lapping.gain, mix.water * 0.12);
    towards(this.crickets, mix.night * (1 - mix.rain) * (1 - mix.snow) * 0.016);

    const raining = mix.rain > 0.05;
    if (now > this.nextDrip && (raining || mix.wet > 0.25)) {
      const perSecond = raining ? 3 + mix.rain * 16 : mix.wet * 5;
      this.nextDrip = now + between(0.3, 1.7) / perSecond;
      this.#drip(0.02 + 0.012 * mix.wet);
    }
    if (now > this.nextBird) {
      this.nextBird = now + 0.5 + between(0, mix.morning ? 1.4 : 4);
      if (mix.day > 0.5 && mix.rain < 0.25 && Math.random() < 0.85) this.#chirp();
    }
  }
}
