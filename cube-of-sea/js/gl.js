// A thin layer over WebGL2: programs that set uniforms by name, textures and render targets.

export function openGL(canvas) {
  const gl = canvas.getContext('webgl2', { alpha: false, antialias: false, depth: false, stencil: false, powerPreference: 'high-performance' });
  if (!gl) return null;
  if (!gl.getExtension('EXT_color_buffer_float')) return null; // needed for the wave textures
  gl.parallel = gl.getExtension('KHR_parallel_shader_compile');
  gl.slanted = gl.getExtension('EXT_texture_filter_anisotropic'); // keeps textures sharp when seen at an angle
  gl.nothing = gl.createVertexArray();
  return gl;
}

const number = (src) => src.split('\n').map((l, i) => `${String(i + 1).padStart(4)} ${l}`).join('\n');

export class Program {
  constructor(gl, name, vs, fs) {
    this.gl = gl;
    this.name = name;
    this.parts = [[gl.VERTEX_SHADER, vs], [gl.FRAGMENT_SHADER, fs]].map(([type, src]) => {
      const s = gl.createShader(type);
      gl.shaderSource(s, src);
      gl.compileShader(s);
      return { s, src };
    });
    this.id = gl.createProgram();
    for (const { s } of this.parts) gl.attachShader(this.id, s);
    gl.linkProgram(this.id);
  }

  /** True once the driver has finished, without making it wait. */
  get done() {
    const { gl } = this;
    return !gl.parallel || gl.getProgramParameter(this.id, gl.parallel.COMPLETION_STATUS_KHR);
  }

  finish() {
    const { gl, id } = this;
    if (!gl.getProgramParameter(id, gl.LINK_STATUS)) {
      const logs = this.parts.map(({ s, src }) => {
        const log = gl.getShaderInfoLog(s);
        return log ? `${log}\n${number(src)}` : '';
      });
      throw new Error(`Shader "${this.name}" failed: ${gl.getProgramInfoLog(id)}\n${logs.join('\n')}`);
    }
    this.uniforms = new Map();
    let unit = 0;
    const count = gl.getProgramParameter(id, gl.ACTIVE_UNIFORMS);
    for (let i = 0; i < count; i++) {
      const u = gl.getActiveUniform(id, i);
      const name = u.name.replace(/\[0\]$/, '');
      const sampler = [gl.SAMPLER_2D, gl.SAMPLER_3D, gl.SAMPLER_2D_SHADOW, gl.SAMPLER_2D_ARRAY].includes(u.type);
      this.uniforms.set(name, { at: gl.getUniformLocation(id, u.name), type: u.type, size: u.size, unit: sampler ? unit++ : -1 });
    }
    gl.useProgram(id);
    for (const u of this.uniforms.values()) if (u.unit >= 0) gl.uniform1i(u.at, u.unit);
    return this;
  }

  /** Makes this the current program and sets every uniform it knows from the given objects. */
  use(...sets) {
    this.gl.useProgram(this.id);
    for (const set of sets) for (const name in set) this.set(name, set[name]);
    return this;
  }

  set(name, v) {
    const { gl } = this;
    const u = this.uniforms.get(name);
    if (!u) return;
    if (u.unit >= 0) {
      gl.activeTexture(gl.TEXTURE0 + u.unit);
      gl.bindTexture(v.target, v.id);
      return;
    }
    switch (u.type) {
      case gl.FLOAT: u.size > 1 ? gl.uniform1fv(u.at, v) : gl.uniform1f(u.at, v); break;
      case gl.INT: case gl.BOOL: gl.uniform1i(u.at, v); break;
      case gl.FLOAT_VEC2: gl.uniform2fv(u.at, v); break;
      case gl.FLOAT_VEC3: gl.uniform3fv(u.at, v); break;
      case gl.FLOAT_VEC4: gl.uniform4fv(u.at, v); break;
      case gl.FLOAT_MAT3: gl.uniformMatrix3fv(u.at, false, v); break;
      case gl.FLOAT_MAT4: gl.uniformMatrix4fv(u.at, false, v); break;
      default: throw new Error(`Uniform ${name}: type ${u.type} not handled`);
    }
  }
}

export class Texture {
  /** depth: slices of a solid texture; layers: separate pictures in one texture, each with so many levels of detail */
  constructor(gl, w, h, { format = 'RGBA16F', data = null, linear = true, wrap = 'CLAMP_TO_EDGE', mips = false, depth = 0, layers = 0, levels = 1, slanted = false } = {}) {
    const [base, type] = {
      RGBA16F: [gl.RGBA, data ? gl.FLOAT : gl.HALF_FLOAT],
      RGBA32F: [gl.RGBA, gl.FLOAT],
      RGBA8: [gl.RGBA, gl.UNSIGNED_BYTE],
      R16F: [gl.RED, data ? gl.FLOAT : gl.HALF_FLOAT],
      RG16F: [gl.RG, gl.HALF_FLOAT],
      DEPTH_COMPONENT24: [gl.DEPTH_COMPONENT, gl.UNSIGNED_INT],
    }[format];
    Object.assign(this, { gl, w, h, format, base, type, mips, target: depth ? gl.TEXTURE_3D : layers ? gl.TEXTURE_2D_ARRAY : gl.TEXTURE_2D, id: gl.createTexture() });
    const t = this.target;
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(t, this.id);
    gl.pixelStorei(gl.UNPACK_ALIGNMENT, 1);
    if (depth) gl.texImage3D(t, 0, gl[format], w, h, depth, 0, base, type, data);
    else if (layers) gl.texStorage3D(t, levels, gl[format], w, h, layers);
    else if (data) gl.texImage2D(t, 0, gl[format], w, h, 0, base, type, data);
    else gl.texStorage2D(t, mips ? Math.floor(Math.log2(Math.max(w, h))) + 1 : 1, gl[format], w, h);
    gl.texParameteri(t, gl.TEXTURE_MAG_FILTER, linear ? gl.LINEAR : gl.NEAREST);
    gl.texParameteri(t, gl.TEXTURE_MIN_FILTER, linear ? (mips || levels > 1 ? gl.LINEAR_MIPMAP_LINEAR : gl.LINEAR) : gl.NEAREST);
    gl.texParameteri(t, gl.TEXTURE_WRAP_S, gl[wrap]);
    gl.texParameteri(t, gl.TEXTURE_WRAP_T, gl[wrap]);
    if (depth) gl.texParameteri(t, gl.TEXTURE_WRAP_R, gl[wrap]);
    if (slanted && gl.slanted) gl.texParameterf(t, gl.slanted.TEXTURE_MAX_ANISOTROPY_EXT, Math.min(4, gl.getParameter(gl.slanted.MAX_TEXTURE_MAX_ANISOTROPY_EXT)));
    if (data && mips) gl.generateMipmap(t);
  }
  upload(data) {
    const { gl } = this;
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(this.target, this.id);
    gl.texSubImage2D(this.target, 0, 0, 0, this.w, this.h, this.base, gl.FLOAT, data);
  }
  makeMips() {
    const { gl } = this;
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(this.target, this.id);
    gl.generateMipmap(this.target);
  }
  free() {
    this.gl.deleteTexture(this.id);
  }
}

/** One or more textures of the same size to draw into. */
export class Target {
  constructor(gl, w, h, opts = {}, count = 1) {
    this.gl = gl;
    this.w = w;
    this.h = h;
    this.tex = Array.from({ length: count }, () => new Texture(gl, w, h, opts));
    this.fb = gl.createFramebuffer();
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.fb);
    this.tex.forEach((t, i) => gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0 + i, gl.TEXTURE_2D, t.id, 0));
    gl.drawBuffers(this.tex.map((_, i) => gl.COLOR_ATTACHMENT0 + i));
    const s = gl.checkFramebufferStatus(gl.FRAMEBUFFER);
    if (s !== gl.FRAMEBUFFER_COMPLETE) throw new Error(`Render target ${opts.format} is incomplete (${s})`);
  }
  bind() {
    this.gl.bindFramebuffer(this.gl.FRAMEBUFFER, this.fb);
    this.gl.viewport(0, 0, this.w, this.h);
  }
  free() {
    for (const t of this.tex) t.free();
    this.gl.deleteFramebuffer(this.fb);
  }
}

/** A depth map that tells whether light gets past it. */
export class ShadowMap {
  constructor(gl, size) {
    this.gl = gl;
    this.size = size;
    this.tex = new Texture(gl, size, size, { format: 'DEPTH_COMPONENT24' });
    gl.bindTexture(gl.TEXTURE_2D, this.tex.id);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_COMPARE_MODE, gl.COMPARE_REF_TO_TEXTURE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_COMPARE_FUNC, gl.LEQUAL);
    this.fb = gl.createFramebuffer();
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.fb);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.TEXTURE_2D, this.tex.id, 0);
    gl.drawBuffers([gl.NONE]);
    this.clear();
  }
  clear() {
    const { gl, size } = this;
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.fb);
    gl.viewport(0, 0, size, size);
    gl.clearDepth(1);
    gl.clear(gl.DEPTH_BUFFER_BIT);
  }
}

/** Indexed or plain geometry. attrs: [[location, size, Float32Array or Uint8Array for 0..1], ...] */
export class Mesh {
  constructor(gl, attrs, index = null) {
    this.gl = gl;
    this.vao = gl.createVertexArray();
    this.buffers = [];
    gl.bindVertexArray(this.vao);
    for (const [loc, size, data] of attrs) {
      this.#fill(gl.ARRAY_BUFFER, data);
      gl.enableVertexAttribArray(loc);
      if (data instanceof Uint8Array) gl.vertexAttribPointer(loc, size, gl.UNSIGNED_BYTE, true, 0, 0);
      else gl.vertexAttribPointer(loc, size, gl.FLOAT, false, 0, 0);
    }
    this.count = attrs[0][2].length / attrs[0][1];
    this.indexed = !!index;
    if (index) {
      this.#fill(gl.ELEMENT_ARRAY_BUFFER, index);
      this.count = index.length;
    }
    gl.bindVertexArray(null);
  }
  #fill(target, data) {
    const { gl } = this, b = gl.createBuffer();
    gl.bindBuffer(target, b);
    gl.bufferData(target, data, gl.STATIC_DRAW);
    this.buffers.push(b);
  }
  draw() {
    const { gl } = this;
    gl.bindVertexArray(this.vao);
    if (this.indexed) gl.drawElements(gl.TRIANGLES, this.count, gl.UNSIGNED_INT, 0);
    else gl.drawArrays(gl.TRIANGLES, 0, this.count);
  }
  free() {
    for (const b of this.buffers) this.gl.deleteBuffer(b);
    this.gl.deleteVertexArray(this.vao);
  }
}
