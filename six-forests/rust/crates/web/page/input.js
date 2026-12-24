// Turns pointers, wheel and keys into what the camera understands.

const KEYS = {
  KeyW: "forward",
  ArrowUp: "forward",
  KeyS: "back",
  ArrowDown: "back",
  KeyA: "left",
  ArrowLeft: "left",
  KeyD: "right",
  ArrowRight: "right",
  KeyE: "up",
  Space: "up",
  KeyQ: "down",
  ShiftLeft: "fast",
  ShiftRight: "fast",
};
/** A press that moves less than this many pixels, for less than this long, is a tap. */
const TAP = { pixels: 5, ms: 400 };

export function listen(canvas, forest, controls) {
  dragToLook(canvas, forest, controls);
  canvas.addEventListener(
    "wheel",
    (e) => {
      e.preventDefault();
      if (forest.zoom(e.deltaY)) controls.sync();
    },
    { passive: false },
  );

  addEventListener("keydown", (e) => {
    // Space presses a button that has the focus, and arrows move a slider; everything else steers
    const control = e.target.closest?.("input,button")?.tagName;
    const busy = control && (e.code === "Space" || (control === "INPUT" && e.code?.startsWith("Arrow")));
    if (busy || e.metaKey || e.ctrlKey || e.altKey || e.target.type === "text") return;
    const key = KEYS[e.code];
    if (!key) return;
    e.preventDefault();
    if (forest.key(key, true)) controls.sync();
  });
  addEventListener("keyup", (e) => KEYS[e.code] && forest.key(KEYS[e.code], false));
  addEventListener("blur", () => forest.release_keys());
}

function dragToLook(canvas, forest, controls) {
  let press = null;
  canvas.addEventListener("pointerdown", (e) => {
    if (press || e.button) return;
    press = { id: e.pointerId, x: e.clientX, y: e.clientY, moved: 0, since: performance.now() };
    canvas.setPointerCapture(e.pointerId);
  });
  canvas.addEventListener("pointermove", (e) => {
    if (e.pointerId !== press?.id) return;
    if (!e.buttons) press = null; // let go where the page could not see it, as over a menu
    if (!press) return;
    const [dx, dy] = [e.clientX - press.x, e.clientY - press.y];
    press.x = e.clientX;
    press.y = e.clientY;
    press.moved += Math.abs(dx) + Math.abs(dy);
    if (press.moved >= TAP.pixels && forest.look(dx, dy)) controls.sync();
  });
  const lift = (e) => {
    if (e.pointerId !== press?.id) return;
    const tapped = e.type === "pointerup" && press.moved < TAP.pixels && performance.now() - press.since < TAP.ms;
    press = null;
    if (!tapped) return;
    const box = canvas.getBoundingClientRect();
    const x = ((e.clientX - box.left) / box.width) * 2 - 1;
    const y = 1 - ((e.clientY - box.top) / box.height) * 2;
    if (forest.focus_at(x, y)) controls.reticle(e.clientX, e.clientY);
  };
  canvas.addEventListener("pointerup", lift);
  canvas.addEventListener("pointercancel", lift);
}
