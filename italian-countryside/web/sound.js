// What one hears: wind in grass and leaves, the waterfall, the stream, crickets, birds, and gravel under wheels and feet.
// All of it is made here from noise and a few tones, and follows where the visitor is.

const rnd = (a, b) => a + (b - a)*Math.random();
const pick = list => list[Math.floor(Math.random()*list.length)];

export class Air {
  on = false;
  #c; #main; #far; #white; #gravel; #voices = {};
  #time = 0; #walked = 0; #next = {bird: 3, bubble: 0};

  toggle() {
    this.on = !this.on;
    if (this.on && !this.#c) this.#make();
    if (!this.#c) return;
    this.#c.resume();
    this.#main.gain.setTargetAtTime(this.on ? .8 : 0, this.#c.currentTime, .5);
  }

  /** Nobody looks at the page. */
  hush(hidden) {
    if (this.#c && this.on) this.#c[hidden ? 'suspend' : 'resume']();
  }

  #noise(seconds, fill) {
    const c = this.#c, b = c.createBuffer(1, seconds*c.sampleRate, c.sampleRate);
    fill(b.getChannelData(0), c.sampleRate);
    return b;
  }

  /** Noise without an end, through filters: [type, frequency, Q]. */
  #loop(buffer, filters, to = this.#main, pan = 0) {
    const c = this.#c, from = new AudioBufferSourceNode(c, {buffer, loop: true, playbackRate: rnd(.94, 1.06)});
    const volume = new GainNode(c, {gain: 0}), side = new StereoPannerNode(c, {pan});
    const nodes = filters.map(([type, frequency, Q]) => new BiquadFilterNode(c, {type, frequency, Q}));
    [from, ...nodes, volume, side, to].reduce((a, b) => a.connect(b));
    from.start(0, rnd(0, buffer.duration));
    return {from, nodes, gain: volume.gain};
  }

  #make() {
    const c = this.#c = new AudioContext();
    const squeeze = new DynamicsCompressorNode(c, {threshold: -14, ratio: 4});
    this.#main = new GainNode(c, {gain: 0});
    this.#main.connect(squeeze).connect(c.destination);
    this.#white = this.#noise(7, d => { for (let i = 0; i < d.length; i++) d[i] = rnd(-1, 1); });
    const brown = this.#noise(9, d => {
      let b = 0;
      for (let i = 0; i < d.length; i++) d[i] = 6*(b = (b + .03*rnd(-1, 1))/1.03);
      for (let i = 0; i < 4000; i++) d[i] *= i/4000, d[d.length - 1 - i] *= i/4000;
    });
    // many small stones that knock together
    this.#gravel = this.#noise(5, (d, rate) => {
      for (let n = 0; n < 1100; n++) {
        const at = Math.floor(rnd(0, d.length - 900)), pitch = rnd(1100, 5200)/rate*2*Math.PI, loud = rnd(.05, 1)**3, dies = rnd(60, 340);
        for (let i = 0; i < 900; i++) d[at + i] += loud*Math.exp(-i/dies)*Math.sin(pitch*i + Math.sin(i*.9)*1.5);
      }
    });
    const ticks = this.#noise(1, (d, rate) => {
      for (let n = 0; n < 24; n++) for (let i = 0; i < 160; i++) d[Math.floor(n*rate/24) + i] = Math.exp(-i/18)*Math.sin(i*4600/rate*6.283);
    });
    // the hills answer a little
    const room = new ConvolverNode(c, {buffer: (() => {
      const b = c.createBuffer(2, 2*c.sampleRate, c.sampleRate);
      for (const k of [0, 1]) {
        const d = b.getChannelData(k);
        for (let i = 0; i < d.length; i++) d[i] = rnd(-1, 1)*Math.exp(-i/c.sampleRate*3.4)*(i > 900 ? .5 : 0);
      }
      return b;
    })()});
    this.#far = new GainNode(c, {gain: 1});
    this.#far.connect(this.#main);
    this.#far.connect(room).connect(new GainNode(c, {gain: .35})).connect(this.#main);

    const v = this.#voices, white = this.#white;
    v.wind = this.#loop(brown, [['lowpass', 380, .3]]);
    v.grass = [-.6, .6].map(pan => this.#loop(white, [['bandpass', 2700, .5], ['lowpass', 5200, .3]], this.#main, pan));
    v.leaves = [-.5, .5].map(pan => this.#loop(white, [['highpass', 2300, .3], ['lowpass', 7800, .3]], this.#main, pan));
    v.falls = [-.4, .4].map(pan => this.#loop(white, [['lowpass', 900, .2], ['highpass', 90, .3]], this.#main, pan));
    v.thunder = this.#loop(brown, [['lowpass', 130, .4]]);
    v.brook = [[620, -.5], [1150, .45], [1900, 0]].map(([f, pan]) => this.#loop(white, [['bandpass', f, 3.5]], this.#main, pan));
    v.crickets = [[4700, -.7, 19], [5600, .65, 26]].map(([f, pan, beat]) => {
      const one = this.#loop(white, [['bandpass', f, 9], ['bandpass', f*1.02, 7]], this.#main, pan);
      const pulse = new OscillatorNode(c, {type: 'sawtooth', frequency: beat}), depth = new GainNode(c, {gain: 0});
      pulse.connect(depth).connect(one.gain);
      pulse.start();
      return {...one, depth: depth.gain, turn: rnd(0, 9)};
    });
    v.wheels = this.#loop(this.#gravel, [['highpass', 500, .3], ['lowpass', 5200, .3]]);
    v.ticks = this.#loop(ticks, [['bandpass', 3600, 1.2]]);
  }

  /** Once per frame: how loud everything is here, see `sounds` in web/src/lib.rs. */
  follow([falls, brook, wood, grass, wheels, steps, track, wind], dt, still) {
    if (!this.on || !this.#c || this.#c.state !== 'running') return;
    const v = this.#voices, now = this.#c.currentTime, t = this.#time += dt;
    const to = (param, value, soon = .25) => param.setTargetAtTime(value, now, soon);
    const blows = still ? 0 : 1;
    const gust = Math.max(0, .45 + .30*Math.sin(t*.37) + .22*Math.sin(t*.83 + 1.3) + .16*Math.sin(t*1.9 + 4))*blows;
    const air = wind*(.35 + gust);
    to(v.wind.gain, .05 + .55*air + .02*wheels);
    to(v.wind.nodes[0].frequency, 240 + 520*air);
    v.grass.forEach((g, k) => to(g.gain, grass*(.004 + .055*air*(k ? 1 : .8))));
    v.leaves.forEach((g, k) => to(g.gain, wood*(.006 + .10*air*(k ? .9 : 1))));
    v.falls.forEach(g => {
      to(g.gain, .55*falls**.8*blows);
      to(g.nodes[0].frequency, 320 + 5200*falls);
    });
    to(v.thunder.gain, 1.3*falls**1.5*blows);
    v.brook.forEach((g, k) => {
      to(g.gain, .20*brook*(1 + .5*Math.sin(t*(2.1 + k) + k))*blows);
      to(g.nodes[0].frequency, [620, 1150, 1900][k]*(1 + .16*Math.sin(t*(3.3 + 1.7*k))), .1);
    });
    v.crickets.forEach((g, k) => {
      const sings = Math.max(0, Math.sin(t*.23 + g.turn + k*2.4))*grass*(1 - .7*wood)*(1 - Math.min(1, 3*falls))*blows;
      to(g.gain, .020*sings);
      to(g.depth, .018*sings);
    });
    const rolls = Math.min(wheels/5, 1.6);
    to(v.wheels.gain, .55*rolls*(.3 + .7*track), .12);
    to(v.wheels.from.playbackRate, .55 + .45*rolls, .12);
    to(v.ticks.gain, wheels > 5.2 ? .025 : 0, .1);
    to(v.ticks.from.playbackRate, Math.max(.2, wheels/5), .1);
    if (still) return;

    // a step to every 0.72 metres, quicker ones are longer
    this.#walked += steps*dt;
    if (this.#walked > .72 + .08*steps) {
      this.#walked = 0;
      this.#step(track, Math.min(1, .5 + steps*.12));
    }
    while (brook > .05 && this.#next.bubble < t + .1) {
      this.#next.bubble = Math.max(this.#next.bubble, t) + rnd(.02, .16)/Math.max(brook, .2);
      this.#blip(now + this.#next.bubble - t, rnd(380, 1300), rnd(1.15, 1.7), rnd(.025, .07), .06*brook*rnd(.3, 1), rnd(-.6, .6), 'sine', this.#main);
    }
    if (t > this.#next.bird) this.#next.bird = t + this.#sing(grass, wood, falls);
  }

  #blip(at, pitch, bend, long, loud, pan = 0, type = 'sine', to = this.#far) {
    const c = this.#c, tone = new OscillatorNode(c, {type, frequency: pitch}), volume = new GainNode(c, {gain: 0});
    at = Math.max(at, c.currentTime);
    tone.frequency.setValueAtTime(pitch, at);
    tone.frequency.exponentialRampToValueAtTime(pitch*bend, at + long);
    volume.gain.setValueAtTime(0, at);
    volume.gain.linearRampToValueAtTime(loud, at + long*.25);
    volume.gain.linearRampToValueAtTime(0, at + long);
    tone.connect(volume).connect(new StereoPannerNode(c, {pan})).connect(to);
    tone.start(at);
    tone.stop(at + long + .02);
  }

  #step(track, loud) {
    const c = this.#c, from = new AudioBufferSourceNode(c, {buffer: track > .5 ? this.#gravel : this.#white, playbackRate: rnd(.8, 1.1)});
    const filter = new BiquadFilterNode(c, track > .5 ? {type: 'highpass', frequency: 600} : {type: 'bandpass', frequency: 1500, Q: .5});
    const volume = new GainNode(c, {gain: 0}), t = c.currentTime, high = (track > .5 ? .55 : .035)*loud;
    volume.gain.linearRampToValueAtTime(high, t + .02);
    volume.gain.exponentialRampToValueAtTime(.001, t + rnd(.16, .24));
    from.connect(filter).connect(volume).connect(this.#main);
    from.start(t, rnd(0, 4), .3);
  }

  /** One of the birds has its say. Returns the seconds until the next. */
  #sing(grass, wood, falls) {
    const now = this.#c.currentTime + .05, near = Math.max(0, 1 - 1.6*falls), pan = rnd(-.8, .8);
    if (near < .05) return 4;
    const kind = Math.random();
    let t = now;
    if (wood > .3 ? kind < .15 : kind < .55) { // a lark, high over the fields
      const loud = .020*near*(.4 + .6*grass), end = now + rnd(5, 11);
      while (t < end) {
        const pitch = rnd(2700, 4600), n = Math.floor(rnd(2, 7)), bend = rnd(.75, 1.35), long = rnd(.035, .075);
        for (let k = 0; k < n; k++, t += long + .018) this.#blip(t, pitch*rnd(.98, 1.02), bend, long, loud*rnd(.5, 1), pan);
        t += rnd(0, .06);
      }
    } else if (kind < .9) { // a blackcap or a blackbird in a hedge
      const loud = .030*near, base = pick([1500, 1900, 2300]);
      for (let n = Math.floor(rnd(5, 12)); n; n--) {
        const long = rnd(.07, .21);
        this.#blip(t, base*pick([1, 1.122, 1.26, 1.335, 1.5, 1.68]), rnd(.82, 1.2), long, loud*rnd(.5, 1), pan);
        t += long + rnd(.01, .09);
      }
    } else { // a cuckoo, far away
      for (let n = Math.floor(rnd(4, 9)); n; n--, t += 1.25) {
        this.#blip(t, 655, .985, .17, .016*near, pan);
        this.#blip(t + .36, 522, .985, .26, .016*near, pan);
      }
    }
    return t - now + rnd(1.5, 8);
  }
}
