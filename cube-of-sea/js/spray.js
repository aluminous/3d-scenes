// Drops thrown off the water. They fly on the CPU, fall back in, and are drawn as streaks.

import { HALF } from './ocean.js';
import { clamp } from './math.js';

const MAX = 1400;
const { random, PI, sin, cos } = Math;

export class Spray {
  constructor() {
    this.p = new Float32Array(MAX * 3);
    this.v = new Float32Array(MAX * 3);
    this.size = new Float32Array(MAX);
    this.age = new Float32Array(MAX);
    this.life = new Float32Array(MAX);
    this.soft = new Uint8Array(MAX); // 1: a puff of mist, 0: a drop
    this.data = new Float32Array(MAX * 8);
    this.count = 0;
    this.landed = []; // [x, z, size] of the bigger drops that fell in during the last step
  }

  add(x, y, z, vx, vy, vz, size, life, soft = 0) {
    const i = this.count < MAX ? this.count++ : Math.floor(random() * MAX);
    this.p.set([x, y, z], i * 3);
    this.v.set([vx, vy, vz], i * 3);
    this.size[i] = size;
    this.age[i] = 0;
    this.life[i] = life;
    this.soft[i] = soft;
  }

  /** A crown of drops around an impact. power 0..1 */
  crown(x, y, z, power, radius = 0.16, vx = 0, vz = 0) {
    const n = Math.round(8 + 70 * power);
    for (let i = 0; i < n; i++) {
      const a = random() * PI * 2;
      const out = (0.3 + random() * 0.8) * (0.45 + 1.1 * power);
      const up = (0.7 + 2.5 * random() ** 1.7) * (0.5 + 0.9 * power);
      this.add(x + cos(a) * radius, y + 0.02, z + sin(a) * radius, cos(a) * out + vx, up, sin(a) * out + vz, 0.007 + 0.016 * random() ** 2.5, 3);
    }
    const m = Math.round(5 * power);
    for (let i = 0; i < m; i++) {
      const a = random() * PI * 2;
      this.add(x + cos(a) * radius * 0.6, y + 0.05, z + sin(a) * radius * 0.6, cos(a) * 0.4 + vx, 0.7 + random() * power, sin(a) * 0.4 + vz, 0.09 + 0.12 * random() * power, 0.55 + 0.3 * random(), 1);
    }
  }

  step(dt, gravity, heightAt, floor) {
    const { p, v } = this;
    this.landed.length = 0;
    for (let i = 0; i < this.count; i++) {
      const o = i * 3;
      const soft = this.soft[i];
      const drag = 1 - (soft ? 3.2 : 0.35) * dt;
      const g = soft ? 0.25 : 1;
      for (let k = 0; k < 3; k++) {
        v[o + k] = (v[o + k] + gravity[k] * g * dt) * drag;
        p[o + k] += v[o + k] * dt;
      }
      this.age[i] += dt;
      let dead = this.age[i] > this.life[i];
      const inside = Math.abs(p[o]) < HALF && Math.abs(p[o + 2]) < HALF;
      if (!dead && inside && v[o + 1] < 0 && p[o + 1] < heightAt(p[o], p[o + 2])) {
        dead = true;
        if (!soft && this.size[i] > 0.012) this.landed.push([p[o], p[o + 2], this.size[i]]);
      }
      if (p[o + 1] < floor) dead = true;
      if (dead) {
        const l = --this.count;
        if (l !== i) {
          p.copyWithin(o, l * 3, l * 3 + 3);
          v.copyWithin(o, l * 3, l * 3 + 3);
          for (const a of [this.size, this.age, this.life, this.soft]) a[i] = a[l];
          i--;
        }
      }
    }
  }

  // ---------------------------------------------------------------- drawing

  attach(gl) {
    this.gl = gl;
    this.vao = gl.createVertexArray();
    gl.bindVertexArray(this.vao);
    this.buffer = gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER, this.buffer);
    gl.bufferData(gl.ARRAY_BUFFER, this.data.byteLength, gl.DYNAMIC_DRAW);
    for (const loc of [0, 1]) {
      gl.enableVertexAttribArray(loc);
      gl.vertexAttribPointer(loc, 4, gl.FLOAT, false, 32, loc * 16);
      gl.vertexAttribDivisor(loc, 1);
    }
    gl.bindVertexArray(null);
  }

  draw() {
    const { gl, count, p, v, data } = this;
    if (!count) return;
    for (let i = 0; i < count; i++) {
      const o = i * 3, q = i * 8;
      const k = this.age[i] / this.life[i];
      data[q] = p[o];
      data[q + 1] = p[o + 1];
      data[q + 2] = p[o + 2];
      data[q + 3] = this.size[i] * (this.soft[i] ? 0.6 + 1.6 * k : 1);
      data[q + 4] = v[o];
      data[q + 5] = v[o + 1];
      data[q + 6] = v[o + 2];
      data[q + 7] = this.soft[i] ? 0.26 * clamp((1 - k) * 1.6) * clamp(k * 8) : 1.5; // opacity; above 1 marks a drop
    }
    gl.bindBuffer(gl.ARRAY_BUFFER, this.buffer);
    gl.bufferSubData(gl.ARRAY_BUFFER, 0, data.subarray(0, count * 8));
    gl.enable(gl.BLEND);
    gl.blendFuncSeparate(gl.ONE, gl.ONE_MINUS_SRC_ALPHA, gl.ZERO, gl.ONE);
    gl.depthMask(false);
    gl.bindVertexArray(this.vao);
    gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, count);
    gl.depthMask(true);
    gl.disable(gl.BLEND);
  }
}
