// Takes pictures of a page at the places in a list, so that they can be compared with one another.
//
//     node tools/shots.mjs LIST DIR [all]
//     node tools/shots.mjs LIST time
//
// The page is the original, or the port if PORT names the folder that web/build.sh has filled. native/src/shots.rs takes the
// same pictures without a browser. With `all`, every picture on the way to the finished one is written, too, as numbers:
// width, height, then four floats for each texel, the lowest row first. Of shadow maps every fourth texel has to do. That
// works only with the original. With `time`, it measures how long a frame takes instead. Needs Playwright.
import { createServer } from 'node:http';
import { mkdir, readFile, writeFile } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { extname } from 'node:path';

const { chromium } = createRequire(import.meta.url)('playwright');
const [list, dir, all] = process.argv.slice(2);
const port = process.env.PORT;
const root = port ? port + '/' : new URL('../', import.meta.url).pathname;
if (dir !== 'time') await mkdir(dir, { recursive: true });

const text = await readFile(list, 'utf8');
const shots = text.split('\n').map(l => l.trim()).filter(l => l && !l.startsWith('#')).map(l => {
  const [name, z, hour, weather, how, ticks, size] = l.split(/\s+/);
  return { line: l, name, z: +z, hour: +hour, weather, how, ticks: +ticks, size: size.split('x').map(Number) };
});

const types = { '.js': 'text/javascript', '.html': 'text/html', '.wasm': 'application/wasm' };
const server = createServer(async (request, answer) => {
  const path = decodeURIComponent(request.url.split('?')[0]);
  if (request.method === 'POST') {
    const parts = [];
    for await (const part of request) parts.push(part);
    await writeFile(dir + path, Buffer.concat(parts));
    answer.end();
    return;
  }
  const file = path === '/' ? 'index.html' : path.slice(1);
  try {
    const bytes = await readFile(root + file);
    answer.writeHead(200, { 'content-type': types[extname(file)] || 'text/plain' }).end(bytes);
  } catch {
    answer.writeHead(404).end();
  }
}).listen(0);

// WebGPU without a graphics card: with Chromium's own software driver, or with the one that VK_DRIVER_FILES names
const software = ['--enable-unsafe-webgpu', '--ignore-gpu-blocklist', '--enable-unsafe-swiftshader', '--use-angle=swiftshader',
  '--enable-features=Vulkan', '--use-vulkan=swiftshader', ...process.env.VK_DRIVER_FILES ? [] : ['--use-webgpu-adapter=swiftshader']];
const browser = await chromium.launch({ args: port ? software : [] });
const page = await browser.newPage({ viewport: { width: 960, height: 540 } });
page.on('pageerror', e => console.log(e.message));
page.on('console', m => m.type() === 'error' && !m.text().includes('ERR_FAILED') && console.log(m.text().slice(0, 600)));
await page.route(/googleapis|gstatic/, r => r.abort());
await page.addInitScript(() => { globalThis.__test = { on: true }; });
await page.goto(`http://localhost:${server.address().port}/`);
await page.waitForFunction(() => globalThis.__ready, null, { timeout: 100000 });

for (const shot of shots) {
  const start = performance.now();
  await page.setViewportSize({ width: shot.size[0], height: shot.size[1] });
  await page.evaluate(port ? setUpPort : setUp, shot);
  if (dir === 'time') {
    const times = await page.evaluate(port ? measurePort : measure);
    console.log(shot.name.padEnd(10), `${times[3].toFixed(0).padStart(6)} ms, ${times[0].toFixed(0)} to ${times[5].toFixed(0)}`);
    continue;
  }
  const url = await page.evaluate(port ? takePort : take, shot.ticks);
  await writeFile(`${dir}/${shot.name}.png`, Buffer.from(url.split(',')[1], 'base64'));
  if (all) await page.evaluate(writeAll, shot.name);
  console.log(`${shot.name} after ${((performance.now() - start) / 1000).toFixed(1)} s`);
}
await browser.close();
server.close();

// everything as it is before the first tick
async function setUp({ z, hour, weather, how }) {
  const { st, R, life, camAt, land, setWeather, stream, size } = __city;
  const { WEATHER } = await import('./js/env.js');
  const kind = Object.keys(WEATHER).find(k => WEATHER[k].name === weather);
  Object.assign(st, { d: z, time: hour, flow: false, auto: false, speed: 12, target: 12, pace: 1.35 });
  Object.assign(st, { clock: 0, yaw: 0, pitch: 0, idle: 9, flash: 0, strike: 0, next: 1e9, night: 0 });
  setWeather(kind, true);
  Object.assign(life, { at: null, now: 0 });
  __test.free = null;
  land(how.startsWith('walk'), how === 'walk+' ? 1 : -1);
  if (how.includes(',')) {
    const [x, y, turn, pitch] = how.split(',').map(Number), on = camAt(z), yaw = on.heading + turn;
    const fwd = [Math.sin(yaw) * Math.cos(pitch), Math.sin(pitch), Math.cos(yaw) * Math.cos(pitch)];
    __test.free = { cam: [on.x + x, y || on.y, on.z], fwd, up: [0, 1, 0] };
    st.speed = st.target = 0;
  }
  size();
  Object.assign(R, { frame: 0, reset: 1, prevVP: null, topC: null });
  for (const c of R.casc) Object.assign(c, { age: 1e9, L: null });
  while (stream(9) < 1) await new Promise(r => setTimeout(r, 20));
  for (const m of R.meshes.values()) m.fade = 1;
}

async function take(ticks) {
  for (let i = 0; i < ticks; i++) {
    __city.tick(1 / 30);
    await new Promise(r => setTimeout(r));
  }
  return __city.R.canvas.toDataURL('image/png');
}

// milliseconds that six frames take from beginning to end, in order of their size
function measure() {
  const { R, tick } = __city, times = [];
  for (let i = 0; i < 8; i++) {
    const start = performance.now();
    tick(1 / 30);
    R.gl.readPixels(0, 0, 1, 1, R.gl.RGBA, R.gl.UNSIGNED_BYTE, new Uint8Array(4)); // waits until it is drawn
    if (i > 1) times.push(performance.now() - start); // the first frames have more to do
  }
  return times.sort((a, b) => a - b);
}

// the same three for the port, which knows by itself what to do with a line of the list
async function setUpPort({ line, size: [width, height] }) {
  const { city, stream } = __city;
  Object.assign(document.getElementById('view'), { width, height });
  city.pose(line);
  while (stream(9)) await new Promise(r => setTimeout(r, 10));
  city.show_all();
}

async function takePort(ticks) {
  const { city } = __city;
  let url;
  for (let i = 0; i < ticks; i++) {
    city.frame(1 / 30);
    url = document.getElementById('view').toDataURL('image/png'); // it is gone after a while
    await city.settled();
  }
  return url;
}

async function measurePort() {
  const { city } = __city, times = [];
  for (let i = 0; i < 8; i++) {
    const start = performance.now();
    city.frame(1 / 30);
    await city.settled();
    if (i > 1) times.push(performance.now() - start);
  }
  return times.sort((a, b) => a - b);
}

async function writeAll(shot) {
  const { R } = __city, { gl } = R, odd = R.frame - 1 & 1;
  const pictures = {
    color: R.g.cols[0], shape: R.g.cols[1], glow: R.g.cols[2], motion: R.g.cols[3], depth: R.g.dep, heights: R.top.dep,
    shadows: R.shadow.dep, 'sky table': R.sky.t, panorama: R.pano.t, irradiance: R.irr.t, 'raw occlusion': R.ao1.t,
    occlusion: R.ao2.t, clouds: R.cl.t, fog: R.fg.t, composed: R.c2.t, steady: R.hist[1 - odd].t, rain: R.pr.t,
    bloom: R.bl[0].t, exposure: R.ex[odd].t,
  };
  // depth cannot be read as it is, so everything is copied into a picture of numbers first
  const program = gl.createProgram();
  const sources = [
    '#version 300 es\nvoid main() { gl_Position = vec4(gl_VertexID == 1 ? 3. : -1., gl_VertexID == 2 ? 3. : -1., 0., 1.); }',
    `#version 300 es\nprecision highp float; uniform highp sampler2D t; uniform ivec3 o; out vec4 c;
     void main() { c = texelFetch(t, ivec2(gl_FragCoord.xy) * o.z + o.xy, 0); }`,
  ];
  sources.forEach((source, i) => {
    const shader = gl.createShader(i ? gl.FRAGMENT_SHADER : gl.VERTEX_SHADER);
    gl.shaderSource(shader, source);
    gl.compileShader(shader);
    gl.attachShader(program, shader);
  });
  gl.linkProgram(program);
  const copy = async (name, texture, x, y, w, h, every = 1) => {
    const to = gl.createTexture(), frame = gl.createFramebuffer(), values = new Float32Array(w * h * 4);
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, to);
    gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA32F, w, h);
    gl.bindFramebuffer(gl.FRAMEBUFFER, frame);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, to, 0);
    gl.viewport(0, 0, w, h);
    gl.bindTexture(gl.TEXTURE_2D, texture);
    gl.useProgram(program);
    gl.uniform3i(gl.getUniformLocation(program, 'o'), x, y, every);
    gl.bindVertexArray(R.vao0);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    gl.readPixels(0, 0, w, h, gl.RGBA, gl.FLOAT, values);
    gl.deleteTexture(to);
    gl.deleteFramebuffer(frame);
    const body = new Blob([new Uint32Array([w, h]), values]);
    await fetch('/' + encodeURIComponent(`${shot} ${name}`), { method: 'POST', body });
  };
  // shadow maps answer only whether something is in light, unless they are told otherwise
  const answers = (mode, filter) => {
    gl.bindTexture(gl.TEXTURE_2D, R.shadow.dep.t);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_COMPARE_MODE, mode);
    for (const which of [gl.TEXTURE_MIN_FILTER, gl.TEXTURE_MAG_FILTER]) gl.texParameteri(gl.TEXTURE_2D, which, filter);
  };
  answers(gl.NONE, gl.NEAREST);
  for (const [name, { t, w, h }] of Object.entries(pictures)) {
    if (name !== 'shadows') await copy(name + ' 0', t, 0, 0, w, h);
    else for (let i = 0; i < 4; i++) await copy(`shadows ${i}`, t, i % 2 * w / 2, (i >> 1) * h / 2, w / 8, h / 8, 4);
  }
  answers(gl.COMPARE_REF_TO_TEXTURE, gl.LINEAR);
}
