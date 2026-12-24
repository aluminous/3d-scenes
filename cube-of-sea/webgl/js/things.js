// Things in and on the water. A kind is one model and as many copies of it as are needed; twenty numbers
// place each copy and bend it into shape, so that the graphics chip can do the rest (see thing-shaders.js).

const STRIDE = 20;
export const STILL = 0, SOLID = 1, SWIMMER = 2;

export class Kind {
  /**
   * @param model   { position, normal, paint, rig, index } from shape.js
   * @param rig     STILL: one copy, already in place. SOLID: rigid, with up to four joints. SWIMMER: follows a spine
   * @param most    how many copies there can be
   * @param skin    look of the surface, see SKIN in thing-shaders.js
   * @param gloss   strength and roughness of its shine, and how much light comes through it
   * @param wave    how far the tail's swing lags behind the head's (radians), and 0 up and down like a whale or 1 sideways like a fish
   * @param joints  [[pivot, axis], ...] for a solid
   * @param under, over   whether it can be seen in the water, and above it
   */
  constructor(model, { rig = STILL, most = 1, skin = 0, gloss = [0.3, 0.35, 0], wave = [3, 0], sway = 1, joints = [], under = true, over = true } = {}) {
    Object.assign(this, { model, most, under, over, count: rig === STILL ? 1 : 0 });
    this.data = new Float32Array(most * STRIDE);
    const list = (k) => Float32Array.from({ length: 12 }, (_, i) => joints[Math.floor(i / 3)]?.[k][i % 3] ?? (k && i % 3 === 0 ? 1 : 0));
    this.uniforms = { uRig: rig, uSkin: skin, uGloss: gloss, uWave: wave, uSway: sway, uPivot: list(0), uAxis: list(1) };
  }

  /** Places copy i of a solid: rotation (three axes), position, size (one number or three), joint angles, four numbers of its own. */
  solid(i, R, p, size = 1, a = 0, b = 0, c = 0, d = 0, own = null) {
    const { data } = this, o = i * STRIDE;
    for (let k = 0; k < 3; k++) {
      const s = typeof size === 'number' ? size : size[k];
      data[o + k * 4] = R[k * 3] * s;
      data[o + k * 4 + 1] = R[k * 3 + 1] * s;
      data[o + k * 4 + 2] = R[k * 3 + 2] * s;
      data[o + k * 4 + 3] = p[k];
    }
    data[o + 12] = a; data[o + 13] = b; data[o + 14] = c; data[o + 15] = d;
    for (let k = 0; k < 4; k++) data[o + 16 + k] = own ? own[k] : 0;
  }

  /**
   * Places copy i of a swimmer: four points along its spine from nose to tail, the direction of its back, its length,
   * where the tail is in its stroke (radians) and how far that swings, how far the fins are raised, and a number of its own.
   */
  swimmer(i, points, up, size, stroke, swing, fins = 0, own = 0) {
    const { data } = this, o = i * STRIDE;
    for (let k = 0; k < 4; k++) for (let j = 0; j < 3; j++) data[o + k * 4 + j] = points[k][j];
    data[o + 3] = stroke % (2 * Math.PI); data[o + 7] = swing; data[o + 11] = fins; data[o + 15] = own;
    data[o + 16] = up[0]; data[o + 17] = up[1]; data[o + 18] = up[2]; data[o + 19] = size;
  }

  attach(gl) {
    const { position, normal, paint, rig, index } = this.model;
    this.gl = gl;
    this.vao = gl.createVertexArray();
    this.buffers = [];
    const fill = (target, data, use = gl.STATIC_DRAW) => {
      const b = gl.createBuffer();
      gl.bindBuffer(target, b);
      gl.bufferData(target, data, use);
      this.buffers.push(b);
      return b;
    };
    gl.bindVertexArray(this.vao);
    [[position, 3], [normal, 3], [paint, 4], [rig, 4]].forEach(([data, size], at) => {
      if (!data) return gl.vertexAttrib4f(at, 0, 0, 0, 0);
      fill(gl.ARRAY_BUFFER, data);
      gl.enableVertexAttribArray(at);
      if (data instanceof Uint8Array) gl.vertexAttribPointer(at, size, gl.UNSIGNED_BYTE, true, 0, 0);
      else gl.vertexAttribPointer(at, size, gl.FLOAT, false, 0, 0);
    });
    this.copies = fill(gl.ARRAY_BUFFER, this.data.byteLength, gl.DYNAMIC_DRAW);
    for (let k = 0; k < 5; k++) {
      gl.enableVertexAttribArray(4 + k);
      gl.vertexAttribPointer(4 + k, 4, gl.FLOAT, false, STRIDE * 4, k * 16);
      gl.vertexAttribDivisor(4 + k, 1);
    }
    fill(gl.ELEMENT_ARRAY_BUFFER, index);
    gl.bindVertexArray(null);
  }
  /** Hands this frame's copies to the graphics chip. */
  upload() {
    const { gl } = this;
    gl.bindBuffer(gl.ARRAY_BUFFER, this.copies);
    gl.bufferSubData(gl.ARRAY_BUFFER, 0, this.data.subarray(0, this.count * STRIDE));
  }
  draw() {
    const { gl } = this;
    gl.bindVertexArray(this.vao);
    gl.drawElementsInstanced(gl.TRIANGLES, this.model.index.length, gl.UNSIGNED_INT, 0, this.count);
  }
  free() {
    const { gl } = this;
    for (const b of this.buffers) gl.deleteBuffer(b);
    gl.deleteVertexArray(this.vao);
  }
}
