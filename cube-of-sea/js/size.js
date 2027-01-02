// How many pixels to draw.

export const QUALITIES = ['low', 'medium', 'high'];
/** At most: in the picture, and in the water and the ground, which take the most work. */
const PIXELS = { high: [4.2e6, 2.8e6], medium: [2.8e6, 1.3e6], low: [1.7e6, 0.7e6] };

/**
 * For a canvas of w by h points: pixels across and down, and the share of them, along either axis, that the water is worked
 * out for. scale: less than 1 where the device cannot keep up. The water gets softer first, and the rest only after that.
 * chosen: the share of the screen's own pixels that somebody wants, or 0.
 */
export function pixels(w, h, quality, scale = 1, chosen = 0) {
  const most = PIXELS[quality].map((n) => Math.sqrt(n / (w * h)));
  const [all, water] = most.map((n) => Math.min(devicePixelRatio || 1, 3, n));
  const sharp = chosen ? (devicePixelRatio || 1) * chosen : Math.max(all * Math.min(1, 1.6 * scale), 0.3);
  const share = Math.min(1, chosen ? Math.max(most[1] / sharp, 0.3) : Math.max(water * scale, 0.3) / sharp);
  return [...[w, h].map((v) => Math.max(2, Math.round(v * sharp))), share];
}
