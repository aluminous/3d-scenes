// Runs the passes, in order: waves -> surface map -> foam -> shadows -> caustics -> things as seen through the
// water -> scene -> glow -> screen.

import { Program, Texture, Target, Mesh, ShadowMap } from './gl.js';
import * as S from './shaders.js';
import * as T from './thing-shaders.js';
import { m4, v3 } from './math.js';
import { SIDE, HALF, SEA_N, SEA_A, SEA_B } from './ocean.js';

const INDEX = 1.333;
const PAD = 8; // extra texels around the wave texture, so that waves shifted in from outside are there

export const QUALITY = {
  high: { modes: 128, long: 256, short: 128, surface: 768, foam: 512, caustic: 1024, causticGrid: 288, shell: 256, haze: 7, land: 26, bounces: 3, search: 7, shadow: 1536, samples: 4, terrain: 512 },
  medium: { modes: 112, long: 224, short: 128, surface: 512, foam: 384, caustic: 768, causticGrid: 224, shell: 192, haze: 5, land: 22, bounces: 3, search: 6, shadow: 1024, samples: 4, terrain: 384 },
  low: { modes: 96, long: 192, short: 64, surface: 384, foam: 256, caustic: 512, causticGrid: 160, shell: 128, haze: 4, land: 18, bounces: 2, search: 5, shadow: 1024, samples: 2, terrain: 320 },
};
export const longSpacing = (q) => SIDE / (q.long - 1);
export const shortSpacing = (q) => SEA_B / q.short;

export class Renderer {
  constructor(gl, quality) {
    this.gl = gl;
    this.q = quality;
    const q = quality;
    const P = (name, vs, fs) => new Program(gl, name, vs, fs);
    this.programs = {
      noise: P('noise', S.SCREEN_VS, S.NOISE_FS),
      sand: P('sand', S.SCREEN_VS, S.SAND_FS),
      tankX: P('tankX', S.SCREEN_VS, S.TANK_X_FS),
      seaX: P('seaX', S.SCREEN_VS, S.SEA_X_FS),
      longZ: P('longZ', S.SCREEN_VS, S.LONG_Z_FS),
      shortZ: P('shortZ', S.SCREEN_VS, S.SHORT_Z_FS),
      surface: P('surface', S.SCREEN_VS, S.SURFACE_FS),
      foam: P('foam', S.SCREEN_VS, S.FOAM_FS),
      caustic: P('caustic', S.CAUSTIC_VS, S.CAUSTIC_FS),
      water: P('water', S.WATER_VS, S.WATER_FS),
      block: P('block', S.BLOCK_VS, S.BLOCK_FS),
      backdrop: P('backdrop', S.SCREEN_VS, S.BACKDROP_FS),
      down: P('down', S.SCREEN_VS, S.DOWN_FS),
      up: P('up', S.SCREEN_VS, S.UP_FS),
      finish: P('finish', S.SCREEN_VS, S.FINISH_FS),
      boat: P('boat', S.BOAT_VS, S.BOAT_FS),
      boatDepth: P('boatDepth', S.BOAT_DEPTH_VS, S.BOAT_DEPTH_FS),
      spray: P('spray', S.SPRAY_VS, S.SPRAY_FS),
      thingWater: P('thingWater', T.THING_VS, T.THING_WATER_FS),
      thingAir: P('thingAir', T.THING_VS, T.THING_AIR_FS),
      thingDepth: P('thingDepth', T.THING_VS, T.THING_DEPTH_FS),
    };
  }

  /** Waits for the shaders without freezing the page, then builds everything that needs them. */
  async load(onProgress = () => {}) {
    const { gl, q } = this;
    const all = Object.values(this.programs);
    for (;;) {
      if (this.gone) return false;
      const done = all.filter((p) => p.done).length;
      onProgress(done / all.length);
      if (done === all.length) break;
      await new Promise((r) => setTimeout(r, 30));
    }
    for (const p of all) p.finish();

    const N = (this.N = q.long + PAD * 2);
    const f32 = { format: 'RGBA32F', linear: false };
    this.coefTank = new Texture(gl, q.modes, q.modes, f32);
    this.coefA = new Texture(gl, SEA_N, SEA_N, f32);
    this.coefB = new Texture(gl, SEA_N, SEA_N, f32);
    this.tankX = new Target(gl, N, q.modes, f32);
    this.seaAX = new Target(gl, N, SEA_N, f32);
    this.seaBX = new Target(gl, q.short, SEA_N, f32);
    this.long = new Target(gl, N, N, f32);
    this.short = new Target(gl, q.short, q.short, f32);
    this.surface = new Target(gl, q.surface, q.surface, { mips: true }, 2);
    this.foam = [0, 1].map(() => new Target(gl, q.foam, q.foam, {}));
    this.caustic = new Target(gl, q.caustic, q.caustic, { mips: true });
    this.flow = new Texture(gl, 32, 32, {});
    this.field = { tex: new Texture(gl, 1, 1, { format: 'R16F', depth: 1, data: new Float32Array([1]) }), min: [0, 0, 0], size: [1, 1, 1] };

    [this.noise, this.sand] = [this.programs.noise, this.programs.sand].map((program) => {
      const t = new Target(gl, 1024, 1024, { format: 'RGBA8', mips: true, wrap: 'REPEAT', slanted: program === this.programs.sand });
      t.bind();
      this.#screen(program);
      t.tex[0].makeMips();
      return t.tex[0];
    });

    this.shell = new Mesh(gl, ...shell(q.shell));
    this.grid = new Mesh(gl, ...grid(q.causticGrid));

    this.shadow = new ShadowMap(gl, q.shadow);
    // Stand-ins for the cubes that have nothing in the water
    this.plain = new Texture(gl, 1, 1, { format: 'RGBA8', data: new Uint8Array(4) });
    this.none = { map: new ShadowMap(gl, 1), seen: new Texture(gl, 1, 1, { layers: 1 }) };
    this.frameNo = 0;
    return true;
  }

  setBoat(mesh, field) {
    const { gl } = this;
    this.boat = new Mesh(gl, [[0, 3, mesh.position], [1, 3, mesh.normal], [2, 1, mesh.paint]], mesh.index);
    this.field.tex.free();
    const [w, h, d] = field.dim;
    this.field = { tex: new Texture(gl, w, h, { format: 'R16F', depth: d, data: field.data }), min: field.min, size: field.size };
  }

  /** Turns a baked ground into textures. */
  ground({ n, data, tint }) {
    const { gl } = this;
    return { height: new Texture(gl, n, n, { data, mips: true }), tint: tint ? new Texture(gl, n, n, { format: 'RGBA8', data: tint, mips: true }) : this.plain };
  }

  /** Shows another cube from now on. place: { maps (from ground()), base, tall, kinds } */
  enter(place) {
    const { gl, q } = this;
    this.place = place;
    for (const f of this.foam) {
      f.bind();
      gl.clearColor(0, 0, 0, 0);
      gl.clear(gl.COLOR_BUFFER_BIT);
    }
    if (place.kinds.length && !this.cast) [this.cast, this.sunk] = [new ShadowMap(gl, q.shadow), new ShadowMap(gl, q.shadow)];
    this.#pictures();
  }

  /** Makes room for the pictures of the things in the water, at the size of the scene. */
  #pictures() {
    const { gl, w, h } = this;
    if (!w || !this.place?.kinds.length || this.seen?.w === w && this.seen?.h === h) return;
    this.#freePictures();
    // RG16F takes half the space, but not every device can smooth its edges
    const smooth = (format) => gl.getInternalformatParameter(gl.RENDERBUFFER, gl[format], gl.SAMPLES).includes(this.samples);
    const far = smooth('RG16F') ? 'RG16F' : 'RGBA16F';
    this.seen = new Texture(gl, w, h, { layers: 3, levels: 5 });
    this.seenAt = new Texture(gl, w, h, { layers: 3, levels: 5, format: far });
    this.seenPart = this.#part(gl[far]);
    this.seenFB = gl.createFramebuffer();
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.seenFB);
    [[gl.COLOR_ATTACHMENT0, this.msaaParts[0]], [gl.COLOR_ATTACHMENT1, this.seenPart], [gl.DEPTH_ATTACHMENT, this.msaaParts[1]]].forEach(([at, r]) => gl.framebufferRenderbuffer(gl.FRAMEBUFFER, at, gl.RENDERBUFFER, r));
    gl.drawBuffers([gl.COLOR_ATTACHMENT0, gl.COLOR_ATTACHMENT1]);
    this.seenInto = [this.seen, this.seenAt].map((t) => [0, 1, 2].map((layer) => {
      const fb = gl.createFramebuffer();
      gl.bindFramebuffer(gl.FRAMEBUFFER, fb);
      gl.framebufferTextureLayer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, t.id, 0, layer);
      return fb;
    }));
  }
  #freePictures() {
    const { gl } = this;
    if (!this.seen) return;
    this.seen.free();
    this.seenAt.free();
    gl.deleteRenderbuffer(this.seenPart);
    for (const fb of [this.seenFB, ...this.seenInto.flat()]) gl.deleteFramebuffer(fb);
    this.seen = null;
  }
  #part(format) {
    const { gl, w, h } = this, r = gl.createRenderbuffer();
    gl.bindRenderbuffer(gl.RENDERBUFFER, r);
    gl.renderbufferStorageMultisample(gl.RENDERBUFFER, this.samples, format, w, h);
    return r;
  }

  resize(w, h) {
    const { gl, q } = this;
    if (this.w === w && this.h === h) return;
    this.w = w;
    this.h = h;
    this.scene?.free();
    this.bloom?.forEach((t) => t.free());
    if (this.msaa) {
      gl.deleteFramebuffer(this.msaa);
      this.msaaParts.forEach((r) => gl.deleteRenderbuffer(r));
    }
    this.scene = new Target(gl, w, h, {});
    this.samples = Math.min(q.samples, gl.getParameter(gl.MAX_SAMPLES));
    this.msaaParts = [gl.RGBA16F, gl.DEPTH_COMPONENT24].map((format) => this.#part(format));
    this.msaa = gl.createFramebuffer();
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.msaa);
    [gl.COLOR_ATTACHMENT0, gl.DEPTH_ATTACHMENT].forEach((at, i) => gl.framebufferRenderbuffer(gl.FRAMEBUFFER, at, gl.RENDERBUFFER, this.msaaParts[i]));
    this.bloom = [];
    for (let i = 1; i <= 5; i++) this.bloom.push(new Target(gl, Math.max(2, w >> i), Math.max(2, h >> i), {}));
    this.#pictures();
  }

  /** Keeps the picture that was just drawn, to dissolve from it. */
  keep() {
    const old = new Target(this.gl, this.w, this.h, { format: 'RGBA8' });
    old.bind();
    this.#screen(this.programs.finish, this.last);
    this.old?.free();
    this.old = old;
  }

  #screen(program, ...uniforms) {
    const { gl } = this;
    program.use(...uniforms);
    gl.bindVertexArray(gl.nothing);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
  }

  /** Turns the wave coefficients into the surface map, for `ahead` seconds after the last step. */
  waves(ocean, ahead, time, chop, shortGain) {
    const { gl, q, programs: P, N } = this;
    const dx = longSpacing(q);
    gl.disable(gl.DEPTH_TEST);
    gl.disable(gl.BLEND);
    const { tank, seaA, seaB } = ocean.pack(ahead);
    this.coefTank.upload(tank);
    this.coefA.upload(seaA);
    this.coefB.upload(seaB);
    this.tankX.bind();
    this.#screen(P.tankX, { uCoef: this.coefTank, uModes: q.modes, uX0: -PAD * dx, uDX: dx });
    this.seaAX.bind();
    this.#screen(P.seaX, { uCoef: this.coefA, uX0: -HALF - PAD * dx, uDX: dx, uTile: SEA_A });
    this.long.bind();
    this.#screen(P.longZ, { uTank: this.tankX.tex[0], uSea: this.seaAX.tex[0], uModes: q.modes, uZ0: -PAD * dx, uDZ: dx, uTile: SEA_A });
    this.seaBX.bind();
    this.#screen(P.seaX, { uCoef: this.coefB, uX0: 0, uDX: shortSpacing(q), uTile: SEA_B });
    this.short.bind();
    this.#screen(P.shortZ, { uSea: this.seaBX.tex[0], uDZ: shortSpacing(q), uTile: SEA_B });
    this.surface.bind();
    this.#screen(P.surface, { uLong: this.long.tex[0], uShort: this.short.tex[0], uTerrain: this.place.maps.height, uNoise: this.noise, uPad: PAD, uInvLong: 1 / dx, uInvShort: 1 / shortSpacing(q), uChop: chop, uTime: time, uShortGain: shortGain });
    this.surface.tex[0].makeMips();
  }

  updateFoam(f, dt) {
    const [now, prev] = this.foam;
    now.bind();
    this.#screen(this.programs.foam, this.#boatField(f), { uPrev: prev.tex[0], uSurf: this.surface.tex[0], uTerrain: this.place.maps.height, uFlow: this.flow, uNoise: this.noise, uDt: dt, uTime: f.time, uBreak: f.breakAt, uHullFoam: f.hullFoam, uWash: f.wash, uDrift: f.drift, uSplash: f.splashes, uSplashes: f.splashCount });
    this.foam.reverse(); // [1] is always the latest
  }

  #boatField(f) {
    return { uBoatField: this.field.tex, uFieldMin: this.field.min, uFieldSize: this.field.size, uToBoat: f.toBoat, uBoatOn: f.boatOn ? 1 : 0 };
  }

  /** Draws copies of things with one of the programs. */
  #things(program, kinds, ...uniforms) {
    program.use(...uniforms);
    for (const k of kinds) {
      program.use(k.uniforms);
      k.draw();
    }
  }
  /** Draws the things as seen in each of the ways given, and keeps the picture in a layer that the water can look up. */
  #see(layer, program, kinds, ways, ...uniforms) {
    const { gl, w, h } = this, zero = [0, 0, 0, 0];
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.seenFB);
    gl.viewport(0, 0, w, h);
    gl.clearBufferfv(gl.COLOR, 0, zero);
    gl.clearBufferfv(gl.COLOR, 1, zero);
    gl.clear(gl.DEPTH_BUFFER_BIT);
    for (const way of ways) this.#things(program, kinds, ...uniforms, way);
    [0, 1].forEach((i) => {
      gl.bindFramebuffer(gl.READ_FRAMEBUFFER, this.seenFB);
      gl.readBuffer(gl.COLOR_ATTACHMENT0 + i);
      gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, this.seenInto[i][layer]);
      gl.blitFramebuffer(0, 0, w, h, 0, 0, w, h, gl.COLOR_BUFFER_BIT, gl.NEAREST);
    });
    // Saying that the rest can go saves time, and without it some drivers mix up this picture with the next
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.seenFB);
    gl.invalidateFramebuffer(gl.FRAMEBUFFER, [gl.COLOR_ATTACHMENT0, gl.COLOR_ATTACHMENT1, gl.DEPTH_ATTACHMENT]);
  }

  /**
   * f: { time, sun (world), blockToWorld (mat4), view, proj, eye (world), toBoat, fromBoat, boatOn, look, ... }
   */
  draw(f) {
    const { gl, q, programs: P } = this;
    this.frameNo++;
    const worldToBlock = m4.rigidInv(f.blockToWorld);
    const sun = v3.norm(m4.dir(worldToBlock, f.sun));
    const cam = m4.point(worldToBlock, f.eye);
    const view = m4.mul(f.proj, m4.mul(f.view, f.blockToWorld));
    const B = f.blockToWorld;
    const L = f.look;

    // Sun inside the water: through the surface, and through the cut face across x
    const eta = 1 / INDEX;
    const bend = (n) => {
      const c = v3.dot(n, sun);
      const k = Math.sqrt(1 - eta * eta * (1 - c * c));
      const ray = v3.sub(v3.mul(v3.mul(sun, -1), eta), v3.mul(n, k - eta * c));
      const rs = (eta * c - k) / (eta * c + k), rp = (c - eta * k) / (c + eta * k);
      return { ray, power: c > 0 ? ((1 - 0.5 * (rs * rs + rp * rp)) * c) / k : 0 };
    };
    const top = bend([0, 1, 0]);
    const across = bend([Math.sign(sun[0]) || 1, 0, 0]);
    const light = {
      uSun: sun, uSunWorld: f.sun, uSunColor: L.sun, uToWorld: [B[0], B[1], B[2], B[4], B[5], B[6], B[8], B[9], B[10]],
      uSkyUp: L.up, uSkySide: L.side, uSkyDown: L.down, uHorizon: L.horizon, uZenith: L.zenith, uFloor: L.floor, uGlow: L.glow,
      uRay: top.ray, uRayX: across.ray, uTop: v3.mul(L.sun, top.power), uAcross: v3.mul(L.sun, across.power), uAbsorb: L.absorb, uScatter: L.scatter, uSides: L.sides, uBounce: L.bounce, uPool: L.pool.flat(),
    };
    const { maps: { height, tint }, base, tall } = this.place;
    const boat = this.#boatField(f);
    const kinds = this.place.kinds.filter((k) => k.count), wet = kinds.filter((k) => k.under), dry = kinds.filter((k) => k.over);
    const maps = {
      uSurf: this.surface.tex[0], uShift: this.surface.tex[1], uTerrain: height, uGround: tint, uFoam: this.foam[1].tex[0], uNoise: this.noise, uSand: this.sand,
      uShadow: this.shadow.tex, uCast: (dry.length ? this.cast : this.none.map).tex, uSunk: (wet.length ? this.sunk : this.none.map).tex, uThings: (wet.length ? 1 : 0) + (dry.length ? 2 : 0),
    };
    for (const k of kinds) k.upload();

    // Sun shadow of the boat
    let toShadow = m4.ortho(-1, 1, -1, 1, -1, 1);
    gl.enable(gl.DEPTH_TEST);
    gl.depthFunc(gl.LEQUAL);
    this.shadow.clear();
    if (f.boatOn && this.boat) {
      const c = m4.point(f.fromBoat, [0, 0.35, 0]);
      const eye = v3.mad(c, sun, 6);
      toShadow = m4.mul(m4.ortho(-1.9, 1.9, -1.9, 1.9, 1, 14), m4.lookAt(eye, c, Math.abs(sun[1]) > 0.95 ? [1, 0, 0] : [0, 1, 0]));
      P.boatDepth.use({ uView: m4.mul(toShadow, f.fromBoat) });
      this.boat.draw();
    }
    // And of the things: in the air along the sun, in the water along the bent sun
    const moves = { uCam: cam, uTime: f.time, uShift: maps.uShift, uSurf: maps.uSurf, uVia: 0 };
    const cast = (map, list, towards, low, high, water) => {
      const view = around(towards, low, high);
      map.clear();
      this.#things(P.thingDepth, list, moves, { uView: view, uWater: water });
      return view;
    };
    if (dry.length) maps.uToCast = cast(this.cast, dry, sun, -0.5, tall, 0);
    if (wet.length) maps.uToSunk = cast(this.sunk, wet, v3.mul(top.ray, -1), base, 0.5, 1);

    // Caustics
    gl.disable(gl.DEPTH_TEST);
    this.caustic.bind();
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE);
    P.caustic.use(maps, boat, { uSun: sun, uRay: top.ray, uIndex: INDEX, uFocus: L.focus, uPixel: (SIDE / q.caustic) ** 2 });
    this.grid.draw();
    gl.disable(gl.BLEND);
    this.caustic.tex[0].makeMips();

    const shared = { uView: view, uCam: cam, uTime: f.time, uToShadow: toShadow, uBase: base, uCaustic: this.caustic.tex[0], uSeen: this.none.seen, uSeenAt: this.none.seen };
    gl.enable(gl.DEPTH_TEST);

    // The things as they look through the cut faces, through flat water from above, and mirrored by it
    if (wet.length) {
      const through = (n, w, edge) => ({ uVia: 1, uPlane: [...n, w], uEdge: edge });
      const sides = [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]].filter((n) => v3.dot(n, cam) > HALF).map((n) => through(n, HALF, HALF + 0.001));
      this.#see(0, P.thingWater, wet, sides, light, maps, shared);
      this.#see(1, P.thingWater, wet, cam[1] > 0.05 ? [through([0, 1, 0], 0, 99)] : [], light, maps, shared);
    }
    if (dry.length) this.#see(2, P.thingAir, dry, cam[1] > 0.05 ? [{ uVia: 2 }] : [], light, maps, shared);
    if (kinds.length) {
      this.seen.makeMips();
      this.seenAt.makeMips();
      Object.assign(shared, { uSeen: this.seen, uSeenAt: this.seenAt });
    }

    // Scene
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.msaa);
    gl.viewport(0, 0, this.w, this.h);
    gl.clear(gl.DEPTH_BUFFER_BIT);
    if (f.boatOn && this.boat) {
      P.boat.use(light, maps, boat, shared, { uFromBoat: f.fromBoat, uNight: L.night || 0 });
      this.boat.draw();
    }
    if (dry.length) this.#things(P.thingAir, dry, light, maps, shared, { uVia: 0 });
    // Water first: it hides most of the seabed, which then need not be shaded
    P.water.use(light, maps, boat, shared, { uGlint: L.glint, uRipple: f.ripple, uBed: L.bed, uBounces: q.bounces, uHaze: q.haze, uLand: q.land, uSearch: q.search, uStuff: this.place.stuff });
    this.shell.draw();
    P.block.use(light, maps, boat, shared, { uStuff: this.place.stuff, uSeam: this.place.seam || 0 });
    this.shell.draw();
    const up = m4.dir(worldToBlock, [0, 1, 0]);
    this.#screen(P.backdrop, light, shared, { uUnproject: m4.invert(view), uUp: up, uBackLight: L.back[0], uBackMid: L.back[1], uBackDark: L.back[2], uShadowTint: L.shadow, uAspect: this.w / this.h, uFloorAt: f.ground });
    if (f.spray && f.spray.count) {
      P.spray.use(light, shared, { uAhead: f.ahead });
      f.spray.draw();
    }

    gl.bindFramebuffer(gl.READ_FRAMEBUFFER, this.msaa);
    gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, this.scene.fb);
    gl.blitFramebuffer(0, 0, this.w, this.h, 0, 0, this.w, this.h, gl.COLOR_BUFFER_BIT, gl.NEAREST);
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.msaa);
    gl.invalidateFramebuffer(gl.FRAMEBUFFER, [gl.COLOR_ATTACHMENT0, gl.DEPTH_ATTACHMENT]);

    // Glow and tone
    gl.disable(gl.DEPTH_TEST);
    let from = this.scene.tex[0];
    this.bloom.forEach((t, i) => {
      t.bind();
      this.#screen(P.down, { uTex: from, uCut: i ? 0 : 1.1 });
      from = t.tex[0];
    });
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE);
    for (let i = this.bloom.length - 1; i > 0; i--) {
      this.bloom[i - 1].bind();
      this.#screen(P.up, { uTex: this.bloom[i].tex[0] });
    }
    gl.disable(gl.BLEND);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.viewport(0, 0, gl.drawingBufferWidth, gl.drawingBufferHeight);
    this.last = { uScene: this.scene.tex[0], uBloom: this.bloom[0].tex[0], uExposure: L.exposure, uFrame: this.frameNo % 32, uOld: f.fade ? this.old.tex[0] : this.plain, uFade: f.fade || 0 };
    this.#screen(P.finish, this.last);
  }
}

/** A view of the whole block from one direction, for its shadows: from a height of low to high. */
function around(towards, low, high) {
  const eye = v3.mul(towards, 20), look = m4.lookAt(eye, [0, 0, 0], Math.abs(towards[1]) > 0.95 ? [1, 0, 0] : [0, 1, 0]);
  const a = [99, 99, 99], b = [-99, -99, -99], e = HALF + 0.05;
  for (const x of [-e, e]) for (const z of [-e, e]) for (const y of [low, high]) m4.point(look, [x, y, z]).forEach((v, k) => {
    a[k] = Math.min(a[k], v);
    b[k] = Math.max(b[k], v);
  });
  return m4.mul(m4.ortho(a[0], b[0], a[1], b[1], -b[2], -a[2]), look);
}

/** The top as a grid plus the four cut faces as strips: attribute (u, v, face). */
function shell(n) {
  const at = [], index = [];
  for (let j = 0; j <= n; j++) for (let i = 0; i <= n; i++) at.push(i / n, j / n, 0);
  for (let j = 0; j < n; j++)
    for (let i = 0; i < n; i++) {
      const a = j * (n + 1) + i;
      index.push(a, a + n + 1, a + 1, a + 1, a + n + 1, a + n + 2);
    }
  for (let f = 1; f <= 4; f++) {
    const base = at.length / 3;
    for (let i = 0; i <= n; i++) at.push(i / n, 0, f, i / n, 1, f);
    for (let i = 0; i < n; i++) {
      const a = base + i * 2;
      index.push(a, a + 1, a + 2, a + 2, a + 1, a + 3);
    }
  }
  return [[[0, 3, new Float32Array(at)]], new Uint32Array(index)];
}

function grid(n) {
  const at = [], index = [];
  for (let j = 0; j <= n; j++) for (let i = 0; i <= n; i++) at.push(i / n, j / n);
  for (let j = 0; j < n; j++)
    for (let i = 0; i < n; i++) {
      const a = j * (n + 1) + i;
      index.push(a, a + n + 1, a + 1, a + 1, a + n + 1, a + n + 2);
    }
  return [[[0, 2, new Float32Array(at)]], new Uint32Array(index)];
}
