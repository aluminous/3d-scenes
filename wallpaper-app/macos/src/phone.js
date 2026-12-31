// What android/panel.html calls Phone, for a window on a Mac. build.sh puts it in front of the page's own script; panel.rs is the other half.
const Phone = (() => {
  let { about, is } = /*now*/;
  let sent = 0;
  const tell = (...what) => webkit.messageHandlers.scene.postMessage(JSON.stringify(what));
  addEventListener("error", (e) => { if (!/^ResizeObserver/.test(e.message)) tell("fail", e.message); }); // that one is only a remark
  addEventListener("contextmenu", (e) => e.preventDefault());
  // which keys are for the page: 2 for a slider, which takes the arrows too, 1 for a button, 0 for nothing
  const focus = () => tell("focus", document.activeElement?.matches("input") ? 2 : document.activeElement?.matches("button") ? 1 : 0);
  addEventListener("focusin", focus);
  addEventListener("focusout", () => setTimeout(focus));
  return {
    about: () => JSON.stringify(about),
    state: () => JSON.stringify(is),
    set(id, v) { is.values[id] = v; tell("set", id, v, ++sent); },
    /** From Rust: how all of it stands, once `heard` of the choices had arrived. If another is on its way, there is a newer answer soon. */
    now(state, heard) { if (heard === sent) is = state; },
    act: (what) => tell("act", what),
    aside: (on) => tell("aside", on),
    fail: (why) => tell("fail", why),
    ready: () => tell("ready"),
    regions: (all) => tell("regions", all ? all.split(",").map(Number) : []),
  };
})();
