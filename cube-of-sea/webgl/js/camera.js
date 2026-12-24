// An orbiting camera that keeps the whole block inside the free part of the screen.

import { clamp, ease, mix, m4, v3 } from './math.js';
import { HALF } from './ocean.js';

const HOME = { az: Math.PI / 4, el: 0.56 };
const LENS = Math.tan((12.5 * Math.PI) / 180); // half the field of view across the shorter side

export class Camera {
  constructor() {
    this.w = this.h = 1;
    this.base = -6.1; // underside of the block
    this.peak = null; // the highest thing on it, if it stands out
    this.reach = 36;
    this.shift = [0, 0];
    this.sweep = 0; // a turn that dies away by itself, for the arrival of another cube
    this.home();
  }

  home() {
    this.az = HOME.az;
    this.el = HOME.el;
    this.zoom = this.zoomWant = 1;
    this.spin = [0, 0];
    this.held = false;
    this.moving = true;
  }

  /** size of the view, and the margins that the controls take up, all in CSS pixels */
  layout(w, h, { left, right, top, bottom }) {
    this.w = w;
    this.h = h;
    const corners = [];
    for (const x of [-HALF, HALF]) for (const z of [-HALF, HALF]) for (const y of [this.base, 0.55]) corners.push([x, y, z]);
    if (this.peak) corners.push(this.peak);
    const across = (w - left - right) / w, down = (h - top - bottom) / h;
    let reach = 36, box;
    for (let i = 0; i < 12; i++) {
      const { view, proj } = this.#matrices(HOME.az, HOME.el, reach, [0, 0]);
      const vp = m4.mul(proj, view);
      box = [9, -9, 9, -9];
      for (const c of corners) {
        const cw = vp[3] * c[0] + vp[7] * c[1] + vp[11] * c[2] + vp[15];
        const [x, y] = m4.point(vp, c).map((v) => v / cw);
        box = [Math.min(box[0], x), Math.max(box[1], x), Math.min(box[2], y), Math.max(box[3], y)];
      }
      reach *= mix(1, Math.max((box[1] - box[0]) / 2 / across, (box[3] - box[2]) / 2 / down), 0.95);
    }
    this.reach = reach;
    this.shift = [(left - right) / w - (box[0] + box[1]) / 2, (bottom - top) / h - (box[2] + box[3]) / 2];
    this.moving = true;
  }

  /** Turns the view by a drag of dx, dy pixels. */
  turn(dx, dy) {
    const k = 3.4 / Math.min(this.w, this.h, 900);
    this.az -= dx * k;
    this.el += dy * k;
    this.moving = true;
  }
  scale(f) {
    this.zoomWant = clamp(this.zoomWant * f, 0.7, 2.6);
    this.moving = true;
  }

  update(dt) {
    if (this.held) {
      // Remember how fast it is going, for when it is let go
      const k = ease(dt, 0.05), was = this.was || [this.az, this.el];
      this.spin = [this.az - was[0], this.el - was[1]].map((d, i) => mix(this.spin[i], clamp(d / Math.max(dt, 1e-3), -4, 4), k));
    } else {
      this.az += this.spin[0] * dt;
      this.el += this.spin[1] * dt;
      const f = Math.exp(-dt / 0.28);
      this.spin = this.spin.map((v) => (Math.abs(v) < 0.004 ? 0 : v * f));
    }
    this.was = [this.az, this.el];
    this.sweep = Math.abs(this.sweep) < 0.001 ? 0 : this.sweep * Math.exp(-dt / 0.3);
    // Soft limits: from just above the waterline to nearly overhead
    const lo = -0.02, hi = 1.45;
    const el = clamp(this.el, lo, hi);
    if (el !== this.el) this.el = mix(this.el, el, ease(dt, this.held ? 0.03 : 0.09));
    this.el = clamp(this.el, lo - 0.02, Math.PI / 2 - 0.01);
    const z = mix(this.zoom, this.zoomWant, ease(dt, 0.09));
    this.moving = this.held || !!this.sweep || !!this.spin[0] || !!this.spin[1] || Math.abs(z - this.zoom) > 1e-4 || Math.abs(el - this.el) > 1e-4;
    this.zoom = z;
  }

  #matrices(az, el, reach, shift) {
    const a = this.w / this.h;
    const proj = m4.perspective(2 * Math.atan(a > 1 ? LENS : LENS / a), a, Math.max(0.5, reach - 14), reach + 60);
    proj[8] = -shift[0];
    proj[9] = -shift[1];
    const target = [0, 0.3 + this.base / 2, 0];
    const eye = v3.add(target, v3.mul([Math.sin(az) * Math.cos(el), Math.sin(el), Math.cos(az) * Math.cos(el)], reach));
    return { proj, eye, view: m4.lookAt(eye, target, [0, 1, 0]) };
  }
  matrices() {
    const m = this.#matrices(this.az + this.sweep, this.el, Math.max(this.reach / this.zoom, 13), this.shift);
    this.eye = m.eye;
    this.back = m4.invert(m4.mul(m.proj, m.view));
    return m;
  }

  /** The ray under a point of the screen (CSS pixels), in world space. */
  ray(px, py) {
    const x = (px / this.w) * 2 - 1, y = 1 - (py / this.h) * 2, m = this.back;
    const w = m[3] * x + m[7] * y + m[11] + m[15];
    const far = m4.point(m, [x, y, 1]).map((v) => v / w);
    return { ro: this.eye, rd: v3.norm(v3.sub(far, this.eye)) };
  }

  /** A direction on the screen (right, towards the viewer) as a direction in the horizontal plane [x, z]. */
  flat(right, near) {
    const c = Math.cos(this.az), s = Math.sin(this.az);
    return [right * c + near * s, near * c - right * s];
  }
  /** The other way round. */
  screen(x, z) {
    const c = Math.cos(this.az), s = Math.sin(this.az);
    return [x * c - z * s, x * s + z * c];
  }
}
