// Cuts the scanned fir sapling into its separate shoots and photographs each one, stem down and square to its flattest side,
// as colour and as normals. atlases.py arranges the pictures into sprays. Writes work/shoots/NN_c.png and NN_n.png.
import fs from 'node:fs';
import http from 'node:http';
import path from 'node:path';
import {chromium} from 'playwright';

const HERE = import.meta.dirname;
const PAGE = `<!DOCTYPE html><canvas id="c"></canvas><script type="importmap">{"imports":{"three":"/node_modules/three/build/three.module.js","three/addons/":"/node_modules/three/examples/jsm/"}}</script>`;
const TYPES = {'.js': 'text/javascript', '.jpg': 'image/jpeg', '.gltf': 'application/json'};
const server = http.createServer((q, r) => {
  if (q.url === '/') { r.writeHead(200, {'content-type': 'text/html'}); return r.end(PAGE); }
  const file = path.join(HERE, path.normalize(decodeURIComponent(q.url)));
  fs.readFile(file, (e, d) => { r.writeHead(e ? 404 : 200, {'content-type': TYPES[path.extname(file)] || 'application/octet-stream'}); r.end(d); });
}).listen(0, '127.0.0.1');
await new Promise(r => server.once('listening', r));

// drawn in software, so the result does not depend on the graphics card
const browser = await chromium.launch({args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist']});
const page = await browser.newPage();
page.on('pageerror', e => { throw e; });
await page.goto(`http://127.0.0.1:${server.address().port}/`);

const pictures = await page.evaluate(async () => {
  const THREE = await import('three'), {GLTFLoader} = await import('three/addons/loaders/GLTFLoader.js');
  const canvas = document.getElementById('c');
  const gl = new THREE.WebGLRenderer({canvas, antialias: true, alpha: true, preserveDrawingBuffer: true});
  const {scene} = await new GLTFLoader().loadAsync('/work/fir_sapling/m.gltf');
  scene.updateMatrixWorld(true);

  // Triangles that share or touch a 7.5 mm cell belong together. Nearly empty cells are left out, so that stray needle tips
  // don't join two shoots.
  const CELL = .0075, shoots = [], v = new THREE.Vector3();
  scene.traverse(mesh => {
    if (!mesh.isMesh || !/_1$/.test(mesh.name)) return;
    const position = mesh.geometry.attributes.position, index = mesh.geometry.index.array, count = index.length / 3;
    const centre = new Float32Array(count * 3), cells = new Map();
    for (let t = 0; t < count; t++) {
      let x = 0, y = 0, z = 0;
      for (let k = 0; k < 3; k++) { v.fromBufferAttribute(position, index[t * 3 + k]).applyMatrix4(mesh.matrixWorld); x += v.x / 3; y += v.y / 3; z += v.z / 3; }
      centre.set([x, y, z], t * 3);
      const at = [x, y, z].map(q => Math.floor(q / CELL)), key = at.join('_');
      if (!cells.has(key)) cells.set(key, {at, triangles: [], group: -1});
      cells.get(key).triangles.push(t);
    }
    const kept = new Map([...cells].filter(([, c]) => c.triangles.length >= 6)), groups = [];
    for (const cell of kept.values()) {
      if (cell.group >= 0) continue;
      const queue = [cell], id = groups.push([]) - 1;
      cell.group = id;
      while (queue.length) {
        const {at} = queue.pop();
        for (let i = -1; i <= 1; i++) for (let j = -1; j <= 1; j++) for (let k = -1; k <= 1; k++) {
          const next = kept.get(`${at[0] + i}_${at[1] + j}_${at[2] + k}`);
          if (next && next.group < 0) { next.group = id; queue.push(next); }
        }
      }
    }
    for (const cell of kept.values()) groups[cell.group].push(...cell.triangles);
    for (const triangles of groups) if (triangles.length >= 500) shoots.push({mesh, triangles, centre});
  });

  // principal axes of a symmetric 3x3 matrix, longest first (Jacobi rotations)
  const axes = a => {
    const u = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
    for (let turn = 0; turn < 30; turn++) for (const [p, q] of [[0, 1], [0, 2], [1, 2]]) {
      if (Math.abs(a[p][q]) < 1e-12) continue;
      const th = .5 * Math.atan2(2 * a[p][q], a[q][q] - a[p][p]), c = Math.cos(th), s = Math.sin(th);
      for (let k = 0; k < 3; k++) { const x = a[k][p], y = a[k][q]; a[k][p] = c * x - s * y; a[k][q] = s * x + c * y; }
      for (let k = 0; k < 3; k++) { const x = a[p][k], y = a[q][k]; a[p][k] = c * x - s * y; a[q][k] = s * x + c * y; }
      for (let k = 0; k < 3; k++) { const x = u[k][p], y = u[k][q]; u[k][p] = c * x - s * y; u[k][q] = s * x + c * y; }
    }
    return [0, 1, 2].map(i => ({size: a[i][i], v: new THREE.Vector3(u[0][i], u[1][i], u[2][i])})).sort((x, y) => y.size - x.size).map(e => e.v);
  };

  // One shoot in its own frame: y from stem to tip, z square to its flattest side. The file holds three saplings side by side.
  const STEM = {r_1: [0, 0], '9_1': [.98, 0], '5_1': [2, 0]};
  const cut = ({mesh, triangles, centre}) => {
    const g = mesh.geometry, index = g.index.array, [stemX, stemZ] = STEM[mesh.name.slice(-3)], n = triangles.length * 3;
    const c = new THREE.Vector3(), p = new THREE.Vector3(), spread = [[0, 0, 0], [0, 0, 0], [0, 0, 0]];
    for (const t of triangles) c.add(p.fromArray(centre, t * 3));
    c.divideScalar(triangles.length);
    for (const t of triangles) { const q = p.fromArray(centre, t * 3).sub(c).toArray(); for (let i = 0; i < 3; i++) for (let j = 0; j < 3; j++) spread[i][j] += q[i] * q[j]; }
    const e = axes(spread), out = new THREE.Vector3(c.x - stemX, .25 * Math.hypot(c.x - stemX, c.z - stemZ), c.z - stemZ).normalize();
    let y = e[0].normalize();
    if (triangles.length < 1500) y = out.clone().lerp(y.dot(out) < 0 ? y.clone().negate() : y, .6).normalize(); else if (y.dot(out) < 0) y.negate();
    const z = e[2].clone();
    if (z.y < 0) z.negate();
    z.addScaledVector(y, -z.dot(y)).normalize();
    const own = new THREE.Matrix4().makeBasis(new THREE.Vector3().crossVectors(y, z), y, z).setPosition(c).invert().multiply(mesh.matrixWorld);
    const turn = new THREE.Matrix3().getNormalMatrix(own), P = new Float32Array(n * 3), N = new Float32Array(n * 3), U = new Float32Array(n * 2);
    triangles.forEach((t, k) => { for (let i = 0; i < 3; i++) {
      const from = index[t * 3 + i], to = k * 3 + i;
      p.fromBufferAttribute(g.attributes.position, from).applyMatrix4(own).toArray(P, to * 3);
      p.fromBufferAttribute(g.attributes.normal, from).applyMatrix3(turn).normalize().toArray(N, to * 3);
      U[to * 2] = g.attributes.uv.getX(from); U[to * 2 + 1] = g.attributes.uv.getY(from);
    } });
    const shoot = new THREE.BufferGeometry();
    shoot.setAttribute('position', new THREE.BufferAttribute(P, 3)); shoot.setAttribute('normal', new THREE.BufferAttribute(N, 3)); shoot.setAttribute('uv', new THREE.BufferAttribute(U, 2));
    shoot.computeBoundingBox();
    return shoot;
  };

  const look = (map, colour) => new THREE.ShaderMaterial({side: THREE.DoubleSide, uniforms: {t: {value: map}},
    vertexShader: 'varying vec2 u;varying vec3 n,q;void main(){u=uv;q=position;n=normalMatrix*normal;gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);}',
    fragmentShader: `uniform sampler2D t;varying vec2 u;varying vec3 n,q;void main(){
      vec4 c=texture2D(t,u);if(c.a<.5)discard;
      vec3 m=normalize(n)*(gl_FrontFacing?1.:-1.);if(m.z<0.)m=-m;
      float k=mix(.62,1.12,smoothstep(-.012,.016,q.z)); // needles at the back are darker
      gl_FragColor=${colour ? 'vec4(pow(c.rgb*k,vec3(1./2.2)),1.)' : 'vec4(m*.5+.5,1.)'};}`});

  const out = {}; // the well-shaped ones, picked by eye
  for (const i of [3, 6, 7, 9, 13, 18, 19, 24, 25, 26, 28, 29, 33, 43, 45, 49, 55, 57, 61, 62, 63, 64]) {
    const geometry = cut(shoots[i]), {min, max} = geometry.boundingBox, map = shoots[i].mesh.material.map;
    const w = max.x - min.x, h = max.y - min.y, k = 820 / Math.max(w, h), W = Math.ceil(w * k) + 8, H = Math.ceil(h * k) + 8, x = (max.x + min.x) / 2, y = (max.y + min.y) / 2;
    const camera = new THREE.OrthographicCamera(x - W / k / 2, x + W / k / 2, y + H / k / 2, y - H / k / 2, .01, 20), stage = new THREE.Scene(), mesh = new THREE.Mesh(geometry);
    camera.position.z = 5; stage.add(mesh); gl.setSize(W, H, false); gl.setClearColor(0, 0);
    for (const [kind, colour] of [['c', true], ['n', false]]) {
      mesh.material = look(map, colour); gl.render(stage, camera);
      out[`${String(i).padStart(2, '0')}_${kind}.png`] = canvas.toDataURL('image/png').split(',')[1];
    }
    geometry.dispose();
  }
  return out;
});

fs.mkdirSync(HERE + '/work/shoots', {recursive: true});
for (const [name, data] of Object.entries(pictures)) fs.writeFileSync(`${HERE}/work/shoots/${name}`, Buffer.from(data, 'base64'));
console.log(Object.keys(pictures).length, 'pictures in work/shoots');
await browser.close();
server.close();
