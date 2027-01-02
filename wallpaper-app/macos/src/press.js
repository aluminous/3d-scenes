// For `scenes controls`: goes through the sections and does something with everything that can be seen there.
for (const tab of document.querySelectorAll(".tabs button")) {
  if (tab.hidden) continue;
  if (tab.getAttribute("aria-expanded") !== "true") tab.click();
  // the hour goes once the day is another, so that comes last
  const all = [...document.querySelectorAll(".sheet section:not([hidden]) .control:not([hidden])")].sort((a, b) => (a.dataset.id === "day") - (b.dataset.id === "day"));
  for (const c of all) {
    const slider = c.querySelector("input");
    if (slider) {
      slider.value = slider.max;
      slider.dispatchEvent(new Event("input"));
    } else if (c.querySelector(".acts")) c.querySelectorAll(".acts button:not([hidden])").forEach((b) => b.click());
    else [...c.querySelectorAll("button:not([aria-pressed=true]):not([hidden])")].at(-1)?.click();
  }
}
for (const b of document.querySelectorAll("header > button")) b.click();
