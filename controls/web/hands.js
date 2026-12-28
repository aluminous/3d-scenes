// Passes on what fingers, mouse, keys and game controllers do on a page. What it all means is worked out in Rust, in
// controls/src/hands.rs, so that it is the same on every page and in the app.
//
// `scene` has these calls of its Hands: finger(id, by, phase, x, y, ms), key(code, down), wheel(down), hover(x, y),
// sticks(x, y, across, down, rise), lift(by), let_go(), hand_size(width, height), and thumb(), which gives [] or
// [x, y, right, down].

const FINGER = 0, MOUSE = 1, OTHER_BUTTON = 2;
const DOWN = 0, MOVE = 1, UP = 2, CANCEL = 3;

/** The choices that every page offers. `rate` 0: as many frames as the screen shows. `resolution` 0: what the card manages. */
export const RATES = [[30, "30"], [60, "60"], [0, "Highest"]];
export const RESOLUTIONS = [[0, "Dynamic"], [0.5, "50 %"], [0.67, "67 %"], [0.77, "77 %"], [1, "100 %"]];

/**
 * canvas: gets the fingers and the mouse.
 * scene(): the scene, or nothing while there is none.
 * keys: what else keys do on this page, by the key's name in KeyboardEvent.code: { Space() {}, KeyT() {} }.
 * digit(n): what the keys 1 to 9 do.
 * stick: an element with one child, drawn where the thumb is.
 * used(): somebody does something.
 * tap(event): a short touch or click on the picture, whatever the scene makes of it.
 */
export function hands({ canvas, scene, keys = {}, digit, stick, used = () => {}, tap = () => {} }) {
  const down = new Set();
  let began; // the touch that may become a tap
  const size = () => scene()?.hand_size(innerWidth, innerHeight);
  const finger = (e, phase) => {
    const by = e.pointerType === "touch" ? FINGER : e.pointerType === "mouse" && e.buttons & 6 && !(e.buttons & 1) ? OTHER_BUTTON : MOUSE;
    scene().finger(e.pointerId, by, phase, e.clientX, e.clientY, e.timeStamp);
  };

  canvas.addEventListener("pointerdown", (e) => {
    if (!scene()) return;
    size();
    canvas.setPointerCapture(e.pointerId);
    canvas.focus({ preventScroll: true, focusVisible: false }); // no frame around the picture for a finger or the mouse
    down.add(e.pointerId);
    began = down.size === 1 ? e : null;
    canvas.classList.add("held");
    finger(e, DOWN);
    used();
  });
  canvas.addEventListener("pointermove", (e) => {
    if (!scene()) return;
    if (down.has(e.pointerId)) finger(e, MOVE);
    else scene().hover(e.clientX, e.clientY);
  });
  const up = (phase) => (e) => {
    if (!down.delete(e.pointerId) || !scene()) return;
    if (!down.size) canvas.classList.remove("held");
    finger(e, phase);
    if (phase === UP && began?.pointerId === e.pointerId && e.timeStamp - began.timeStamp < 400
      && Math.hypot(e.clientX - began.clientX, e.clientY - began.clientY) < 9) tap(e);
  };
  canvas.addEventListener("pointerup", up(UP));
  canvas.addEventListener("pointercancel", up(CANCEL));
  canvas.addEventListener("contextmenu", (e) => e.preventDefault());
  canvas.addEventListener("wheel", (e) => {
    e.preventDefault();
    // some mice count in lines or pages; a pinch on a trackpad comes as a small turn of the wheel with Ctrl
    scene()?.wheel(e.deltaY * [1, 16, 400][e.deltaMode] * (e.ctrlKey ? 8 : 1));
    used();
  }, { passive: false });

  addEventListener("keydown", (e) => {
    if (!scene() || e.ctrlKey || e.metaKey || e.altKey) return;
    const at = e.target;
    if (at.matches?.("select, textarea, input:not([type=range]):not([type=checkbox]), [contenteditable]")) return;
    if (at.matches?.("input") && e.code.startsWith("Arrow")) return; // these move the slider
    if (at.matches?.("button, input, summary, a") && (e.code === "Space" || e.code === "Enter")) return; // and these press it
    const known = scene().key(e.code, true);
    if (e.code.startsWith("Arrow") || e.code === "Space") e.preventDefault();
    if (known) used();
    if (e.repeat) return;
    const n = /^(?:Digit|Numpad)([1-9])$/.exec(e.code);
    if (n) digit?.(Number(n[1]));
    else keys[e.code]?.(e);
  });
  addEventListener("keyup", (e) => {
    if (e.key === "Meta") scene()?.let_go(); // macOS does not tell when keys pressed along with it are let go
    else scene()?.key(e.code, false);
  });
  const letGo = () => {
    down.clear();
    canvas.classList.remove("held");
    scene()?.let_go();
  };
  addEventListener("blur", letGo);
  document.addEventListener("visibilitychange", () => { if (document.hidden) letGo(); });
  addEventListener("resize", size);

  let playing = false; // a game controller is in use
  let shown = false;
  return {
    size,
    letGo,
    /** Two buttons that lift and lower for as long as they are held. */
    lift(up, sink) {
      for (const [button, by] of [[up, 1], [sink, -1]]) {
        button.addEventListener("pointerdown", (e) => { scene()?.lift(by); button.setPointerCapture(e.pointerId); used(); });
        for (const end of ["pointerup", "pointercancel", "lostpointercapture"]) button.addEventListener(end, () => scene()?.lift(0));
        button.addEventListener("click", (e) => { // from a keyboard or a screen reader
          if (e.detail) return;
          scene()?.lift(by);
          setTimeout(() => scene()?.lift(0), 500);
        });
        button.addEventListener("contextmenu", (e) => e.preventDefault());
      }
    },
    /** Once per frame, before the scene draws: asks the game controllers, and draws the thumb stick. */
    look() {
      const pad = navigator.getGamepads?.().find((p) => p?.connected && p.mapping === "standard");
      if (pad) {
        const pressed = (i) => pad.buttons[i]?.value ?? 0;
        const [x, y, across, along] = pad.axes;
        scene().sticks(x, y, across, along, pressed(7) - pressed(6) + pressed(5) - pressed(4));
        playing = true;
      } else if (playing) {
        playing = false;
        scene().sticks(0, 0, 0, 0, 0);
      }
      if (!stick) return;
      const at = scene().thumb();
      if (at.length || shown) {
        shown = at.length > 0;
        stick.hidden = !shown;
      }
      if (shown) {
        const [x, y, right, low] = at;
        stick.style.left = x + "px";
        stick.style.top = y + "px";
        stick.firstElementChild.style.transform = `translate(${right * 52}px, ${low * 52}px)`;
      }
    },
  };
}
