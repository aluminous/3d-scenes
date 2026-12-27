// Hands on the scene: pointers on the canvas, the two round pads, the sea slider and the keyboard.

import { clamp, smooth, m4 } from './math.js';

const LIFT = 1.25; // how high a hand lifts the yacht
const SEAS = [[0.05, 'Flat calm'], [0.22, 'Light breeze'], [0.42, 'Fresh breeze'], [0.62, 'Strong breeze'], [0.84, 'Near gale'], [2, 'Gale']];

/** A round pad that gives a direction and a strength while it is held. Arrow keys work on it too. */
export class Pad {
  constructor(el, onChange) {
    this.el = el;
    this.knob = el.querySelector('.knob');
    this.keys = new Set();
    this.held = false;
    const set = (x, y) => {
      const l = Math.hypot(x, y);
      if (l > 1) [x, y] = [x / l, y / l];
      this.show(x, y);
      onChange(x, y);
    };
    const move = (e) => {
      if (!this.held) return;
      const r = el.getBoundingClientRect();
      const reach = r.width * 0.36;
      set((e.clientX - r.left - r.width / 2) / reach, (e.clientY - r.top - r.height / 2) / reach);
    };
    const end = () => {
      if (!this.held) return;
      this.held = false;
      el.classList.remove('held');
      set(0, 0);
    };
    el.addEventListener('touchstart', (e) => e.preventDefault(), { passive: false }); // else a tap right after a swipe goes missing
    el.addEventListener('pointerdown', (e) => {
      if (e.button) return;
      this.held = true;
      el.classList.add('held');
      el.setPointerCapture(e.pointerId);
      move(e);
    });
    el.addEventListener('pointermove', move);
    el.addEventListener('pointerup', end);
    el.addEventListener('pointercancel', end);
    const keys = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] };
    const sum = () => {
      let x = 0, y = 0;
      for (const k of this.keys) {
        x += keys[k][0];
        y += keys[k][1];
      }
      set(x, y);
    };
    el.addEventListener('keydown', (e) => {
      if (!keys[e.key]) return;
      e.preventDefault();
      e.stopPropagation();
      this.keys.add(e.key);
      sum();
    });
    el.addEventListener('keyup', (e) => {
      if (!this.keys.delete(e.key)) return;
      sum();
    });
    el.addEventListener('blur', () => {
      if (!this.keys.size) return;
      this.keys.clear();
      if (!this.held) set(0, 0);
    });
  }
  get busy() {
    return this.held || this.keys.size > 0;
  }
  show(x, y) {
    this.knob.style.transform = `translate(${(x * 36).toFixed(2)}%, ${(y * 36).toFixed(2)}%)`;
  }
}

export class Controls {
  /** @param app { canvas, world, camera, picker, onUse(what), onPause(), onCube(number) } */
  constructor(app) {
    Object.assign(this, app);
    this.pointers = new Map(); // id: { x, y, kind }
    this.lift = null; // the yacht in hand: { id, y, age }
    this.keys = new Set();
    this.#canvas();
    this.#keyboard();
  }

  /** Lets go of everything, and turns to another cube. */
  enter(world) {
    for (const [id, p] of this.pointers) {
      if (p.kind === 'water') this.world.lift(id);
      if (p.kind === 'yacht') this.world.dropBoat();
      if (p.kind === 'lean') this.world.setLean(0, 0);
      p.kind = 'none';
      p.found = null;
    }
    this.lift = null;
    this.world.setLean(0, 0); // the pads keep hold only of the cube on show
    this.world.wanted = null;
    this.world = this.picker.world = world;
  }

  /** The ray under a point of the screen, in block space. */
  #ray(x, y) {
    const { ro, rd } = this.camera.ray(x, y);
    const m = m4.rigidInv(this.world.matrix());
    return { ro: m4.point(m, ro), rd: m4.dir(m, rd) };
  }

  /** The creature that a ray meets, if any. */
  #creature(ray) {
    const { life } = this.world;
    return life?.find ? life.find(this.world, ray) : null;
  }

  #canvas() {
    const { canvas, camera, picker, pointers } = this;
    const at = (e) => {
      const r = canvas.getBoundingClientRect();
      return [e.clientX - r.left, e.clientY - r.top];
    };
    const release = (id, p) => {
      if (p.kind === 'water') this.world.lift(id);
      if (p.kind === 'yacht') {
        this.world.dropBoat();
        this.lift = null;
      }
      if (p.kind === 'lean') this.world.setLean(0, 0);
    };
    canvas.addEventListener('contextmenu', (e) => e.preventDefault());
    canvas.addEventListener('touchstart', (e) => e.preventDefault(), { passive: false }); // else a tap right after a swipe goes missing
    canvas.addEventListener('pointerdown', (e) => {
      const [x, y] = at(e);
      canvas.setPointerCapture(e.pointerId);
      const p = { x, y, x0: x, y0: y, kind: 'view' };
      if (pointers.size) {
        // A second finger: both now move the camera
        for (const [id, o] of pointers) {
          release(id, o);
          o.kind = 'view';
        }
      } else if (e.shiftKey) p.kind = 'lean';
      else if (e.button === 0 && !e.ctrlKey && !e.metaKey) {
        const ray = this.#ray(x, y);
        p.found = this.#creature(ray);
        p.since = performance.now();
        const hit = picker.at(ray, e.pointerType === 'mouse' ? 0.05 : 0.2);
        if (hit) {
          p.kind = hit.kind;
          if (hit.kind === 'yacht') {
            p.found = null; // not what lies behind it
            this.world.grabBoat(hit.point);
            this.lift = { id: e.pointerId, y: hit.point[1], age: 0 };
          } else {
            p.level = hit.y;
            this.world.touch(e.pointerId, hit.x, hit.z);
          }
        }
      }
      if (p.kind === 'view') {
        camera.held = true;
        camera.spin = [0, 0];
      }
      pointers.set(e.pointerId, p);
      canvas.dataset.cursor = p.kind === 'water' ? 'water' : 'held';
      this.onUse(p.kind);
    });
    canvas.addEventListener('pointermove', (e) => {
      const [x, y] = at(e);
      const p = pointers.get(e.pointerId);
      if (!p) {
        if (e.pointerType === 'mouse' && !e.buttons) {
          const ray = this.#ray(x, y), hit = picker.at(ray, 0.05)?.kind;
          canvas.dataset.cursor = hit !== 'yacht' && this.#creature(ray) ? 'water' : hit ?? 'view';
        }
        return;
      }
      const dx = x - p.x, dy = y - p.y;
      if (p.kind === 'view') {
        const views = [...pointers.values()].filter((o) => o.kind === 'view');
        const other = views.length > 1 ? views.find((o) => o !== p) : null;
        if (other) {
          const was = Math.hypot(p.x - other.x, p.y - other.y), is = Math.hypot(x - other.x, y - other.y);
          if (was > 20) camera.scale(is / was);
        }
        camera.turn(dx / views.length, dy / views.length);
      } else if (p.kind === 'lean') {
        const reach = Math.min(canvas.clientWidth, canvas.clientHeight) * 0.28;
        this.world.setLean(...camera.flat((x - p.x0) / reach, (y - p.y0) / reach));
      }
      Object.assign(p, { x, y });
      if (p.kind === 'water') {
        const q = picker.level(this.#ray(x, y), p.level);
        this.world.move(e.pointerId, q[0], q[2]);
      }
    });
    const up = (e) => {
      const p = pointers.get(e.pointerId);
      if (!p) return;
      const [x, y] = at(e);
      if (p.found && e.type === 'pointerup' && performance.now() - p.since < 500 && Math.hypot(x - p.x0, y - p.y0) < 10) {
        this.world.life.poke(this.world, p.found);
        this.onUse('creature');
      }
      release(e.pointerId, p);
      pointers.delete(e.pointerId);
      camera.held = [...pointers.values()].some((o) => o.kind === 'view');
      canvas.dataset.cursor = 'view';
    };
    canvas.addEventListener('pointerup', up);
    canvas.addEventListener('pointercancel', up);
    canvas.addEventListener('wheel', (e) => {
      e.preventDefault();
      const d = e.deltaMode ? e.deltaY * 30 : e.deltaY;
      camera.scale(Math.exp(-clamp(d, -120, 120) * (e.ctrlKey ? 0.01 : 0.0016)));
    }, { passive: false });
  }

  #keyboard() {
    const drive = { KeyW: 'up', ArrowUp: 'up', KeyS: 'down', ArrowDown: 'down', KeyA: 'left', KeyD: 'right' };
    const view = { ArrowLeft: 'turnLeft', ArrowRight: 'turnRight', KeyE: 'raise', KeyQ: 'lower' };
    addEventListener('keydown', (e) => {
      if (e.ctrlKey || e.metaKey || e.altKey) return;
      const on = e.target.tagName; // what has the keyboard for itself
      if (/^(input|select|textarea)$/i.test(on) && (e.key.startsWith('Arrow') || e.key === ' ')) return;
      if (/^button$/i.test(on) && e.key === ' ') return;
      const k = drive[e.code] || view[e.code];
      if (k) {
        this.keys.add(k);
        if (drive[e.code]) this.onUse('steer');
      } else if (e.key === ' ') {
        if (!e.repeat) this.onPause();
      } else if (e.key === '+' || e.key === '=') this.camera.scale(1.15);
      else if (e.key === '-') this.camera.scale(1 / 1.15);
      else if (/^Digit[1-4]$/.test(e.code)) this.onCube(e.code[5] - 1);
      else return;
      e.preventDefault();
    });
    addEventListener('keyup', (e) => {
      if (e.key === 'Meta') this.keys.clear(); // a Mac does not tell which keys go up while Command is down
      this.keys.delete(drive[e.code] || view[e.code]);
    });
    addEventListener('blur', () => this.keys.clear());
  }

  update(dt) {
    const { keys, world, camera } = this;
    const on = (k) => (keys.has(k) ? 1 : 0);
    world.keys.throttle = on('up') - 0.7 * on('down');
    world.keys.rudder = on('right') - on('left');
    const right = on('turnRight') - on('turnLeft'), up = on('raise') - on('lower');
    if (right || up) {
      camera.spin = [right * 0.9, up * 0.9];
      camera.moving = true;
    }
    if (this.lift) {
      // The yacht hovers over the spot that the finger points at, and will land there
      const l = this.lift, p = this.pointers.get(l.id);
      l.age += dt;
      if (p) {
        const at = this.picker.level(this.#ray(p.x, p.y), l.y);
        world.dragBoat([at[0], at[1] + LIFT * smooth(0.05, 0.45, l.age), at[2]]);
      }
    }
  }
}

export const seaName = (s) => SEAS.find(([limit]) => s <= limit)[1];
