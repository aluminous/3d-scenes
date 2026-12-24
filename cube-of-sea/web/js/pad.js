// The round pads.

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
      if (this.keys.delete(e.key)) sum();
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
