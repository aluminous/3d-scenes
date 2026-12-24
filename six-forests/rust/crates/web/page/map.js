// The painted map: land from the forest itself, the trail and the walker drawn on top.

/** How many metres the map shows from edge to edge. */
const SPAN = 1240;

/** Draws the land and its trail, filling the canvas. */
export function drawMap(forest, canvas) {
  const size = canvas.width;
  const g = canvas.getContext("2d");
  g.putImageData(new ImageData(new Uint8ClampedArray(forest.map(size, SPAN)), size, size), 0, 0);
  g.strokeStyle = "#f6e7b4";
  g.lineWidth = 1.6;
  g.setLineDash([4, 2.5]);
  g.beginPath();
  const trail = forest.trail();
  for (let i = 0; i < trail.length; i += 2) g.lineTo(...onMap(trail[i], trail[i + 1], size));
  g.closePath();
  g.stroke();
  g.setLineDash([]);
  return canvas;
}

export const onMap = (x, z, size) => [(x / SPAN + 0.5) * size, (z / SPAN + 0.5) * size];
/** A click on the map (0 to 1 across and down) as a place in the world. */
export const offMap = (u, v) => [(u - 0.5) * SPAN, (v - 0.5) * SPAN];

/** A dot where the camera stands, and a fan for what it sees. */
export function drawWalker(g, size, { x, z, yaw, focal }) {
  const [u, v] = onMap(x, z, size);
  const half = Math.atan(18 / focal);
  g.fillStyle = "rgba(255,122,26,.42)";
  g.beginPath();
  g.moveTo(u, v);
  for (const side of [-half, half]) g.lineTo(u + Math.sin(yaw + side) * 46, v + Math.cos(yaw + side) * 46);
  g.fill();
  g.fillStyle = "#ff7a1a";
  g.strokeStyle = "#2c1a10";
  g.lineWidth = 2;
  g.beginPath();
  g.arc(u, v, 5.5, 0, 7);
  g.fill();
  g.stroke();
}
