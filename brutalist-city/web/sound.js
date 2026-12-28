// The sound of the city, all synthesised: wind, rain and thunder, traffic going by, voices in the
// halls, birds by day, and a quiet chord underneath.
const { random, sin, min, max } = Math, rnd = (a, b) => a + (b - a) * random();

export class Sound {
  constructor() {
    const a = this.a = new AudioContext(), n = a.sampleRate * 4, b = a.createBuffer(1, n, a.sampleRate), d = b.getChannelData(0); let l = 0;
    for (let i = 0; i < n; i++) { const w = random() * 2 - 1; l = l * .97 + w * .03; d[i] = w * .35 + l * 2.2; } for (let i = 0; i < 4000; i++) { const k = i / 4000; d[i] = d[i] * k + d[n - 4000 + i] * (1 - k); } this.noise = b;
    this.out = a.createGain(); this.out.gain.value = 0; this.out.connect(a.destination);
    const ch = (type, f, q) => { const s = a.createBufferSource(); s.buffer = b; s.loop = true; s.loopEnd = 4 - 4000 / a.sampleRate; const F = a.createBiquadFilter(); F.type = type; F.frequency.value = f; F.Q.value = q; const g = a.createGain(); g.gain.value = 0; s.connect(F).connect(g).connect(this.out); s.start(0, random() * 3); return { F, g }; };
    this.wind = ch('bandpass', 300, 1.4); this.howl = ch('bandpass', 620, 9); this.rain = ch('highpass', 2600, .4); this.rain2 = ch('bandpass', 900, .5); this.road = ch('lowpass', 170, .7); this.talk = [410, 640, 980].map(f => ch('bandpass', f, 5));
    // the chord: five soft voices, each breathing at its own pace
    const lp = a.createBiquadFilter(); lp.type = 'lowpass'; lp.frequency.value = 700; this.pad = a.createGain(); this.pad.gain.value = .05; this.pad.connect(lp).connect(this.out);
    [110, 164.81, 207.65, 246.94, 329.63].forEach((f, i) => { const o = a.createOscillator(), g = a.createGain(), v = a.createOscillator(), k = a.createGain(); o.type = 'triangle'; o.frequency.value = f; g.gain.value = .22; v.frequency.value = .031 + .017 * i; k.gain.value = .16; v.connect(k).connect(g.gain); o.connect(g).connect(this.pad); o.start(); v.start(); });
    this.nextBird = this.nextCar = 0;
  }
  on(v) { this.a.resume(); this.out.gain.setTargetAtTime(v ? .55 : 0, this.a.currentTime, .5); }
  // p: { day 0 to 1, place, still }
  update(w, speed, t, p = {}) {
    const n = this.a.currentTime, g = .5 + .5 * sin(t * .23) * sin(t * .11 + 1), s = (q, v, k = .4) => q.setTargetAtTime(v, n, k), hall = p.place === 'hall', day = p.day ?? 1, dry = max(0, 1 - w.rain * 4 - w.snow), roof = hall ? .25 : 1;
    s(this.wind.g.gain, (.05 + .19 * w.wind * g) * roof + speed * .0012); s(this.wind.F.frequency, 220 + 260 * g * w.wind + speed * 3); s(this.howl.g.gain, .13 * max(0, w.wind - .4) * g * g * roof); s(this.howl.F.frequency, 480 + 260 * g);
    s(this.rain.g.gain, w.rain * .15 * roof); s(this.rain2.g.gain, w.rain * .2 * roof); s(this.road.g.gain, (hall ? .10 : p.place === 'street' ? .34 : .16) * (.45 + .55 * day), .8);
    this.talk.forEach((c, i) => s(c.g.gain, (hall ? .055 : .012) * (.35 + .65 * day) * (.6 + .4 * sin(t * (2.1 + i * .9) + i * 2) * sin(t * (.7 + i * .3))), .12));
    if (n > this.nextBird) { this.nextBird = n + rnd(.8, 4) * (p.place === 'garden' ? .7 : hall ? 5 : 1.6); if (day > .45 && dry > .5 && w.wind < 1.2) this.bird(hall ? .35 : 1); }
    if (n > this.nextCar) { this.nextCar = n + rnd(1.8, 6) / (.3 + .7 * day); if (p.place === 'street') this.car(w.wet); }
  }
  bird(k) {
    const a = this.a, n = a.currentTime + .05, P = a.createStereoPanner(), G = a.createGain(), kind = random(); P.pan.value = rnd(-.9, .9); G.gain.value = rnd(.012, .05) * k; G.connect(P).connect(this.out); let t = n;
    const note = (f0, f1, len, gap) => { const o = a.createOscillator(), g = a.createGain(); o.frequency.setValueAtTime(f0, t); o.frequency.exponentialRampToValueAtTime(f1, t + len); g.gain.setValueAtTime(0, t); g.gain.linearRampToValueAtTime(1, t + len * .25); g.gain.linearRampToValueAtTime(0, t + len); o.connect(g).connect(G); o.start(t); o.stop(t + len + .02); t += len + gap; };
    if (kind < .35) { const f = rnd(3900, 4700); for (let i = 0, m = 3 + random() * 4 | 0; i < m; i++) { note(f * 1.22, f * 1.18, .09, .02); note(f, f * .97, .12, .09); } } // a tit: two notes, over and over
    else if (kind < .75) for (let i = 0, m = 4 + random() * 5 | 0; i < m; i++) { const f = rnd(1700, 3100); note(f, f * rnd(.82, 1.25), rnd(.09, .22), rnd(.02, .12)); } // a blackbird, making it up
    else for (let i = 0, m = 2 + random() * 5 | 0; i < m; i++) note(rnd(4300, 5200), rnd(3000, 3500), .055, rnd(.08, .3)); // sparrows
  }
  car(wet) {
    const a = this.a, n = a.currentTime + .05, len = rnd(2.2, 3.6), s = a.createBufferSource(), f = a.createBiquadFilter(), g = a.createGain(), P = a.createStereoPanner(), side = random() < .5 ? 1 : -1, top = 420 + 900 * min(1, wet) + rnd(0, 160);
    s.buffer = this.noise; s.loop = true; f.type = 'bandpass'; f.Q.value = .7; f.frequency.setValueAtTime(top * .7, n); f.frequency.linearRampToValueAtTime(top * 1.15, n + len * .45); f.frequency.linearRampToValueAtTime(top * .55, n + len);
    g.gain.setValueAtTime(0, n); g.gain.linearRampToValueAtTime(rnd(.04, .09), n + len * .45); g.gain.linearRampToValueAtTime(0, n + len); P.pan.setValueAtTime(-side * .9, n); P.pan.linearRampToValueAtTime(side * .9, n + len); s.connect(f).connect(g).connect(P).connect(this.out); s.start(n, random() * 2); s.stop(n + len + .1);
  }
  thunder(k) { const a = this.a, n = a.currentTime + .4 + (1 - k) * 2.4, s = a.createBufferSource(), f = a.createBiquadFilter(), g = a.createGain(); s.buffer = this.noise; s.playbackRate.value = .45; f.type = 'lowpass'; f.frequency.setValueAtTime(500 * k + 120, n); f.frequency.exponentialRampToValueAtTime(60, n + 4); g.gain.setValueAtTime(0, n); g.gain.linearRampToValueAtTime(1.6 * k, n + .06); g.gain.setTargetAtTime(.5 * k, n + .1, .25); g.gain.setTargetAtTime(0, n + 1, 1.2); s.connect(f).connect(g).connect(this.out); s.start(n); s.stop(n + 7); }
}
