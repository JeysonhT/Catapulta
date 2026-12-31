// Generates the Catapulta app icon as a dot-matrix SVG (Nothing style).
// Run: node scripts/generate-icon.mjs
import { writeFileSync } from "node:fs";

const GRID = 20;
const CANVAS = 1024;
const CELL = CANVAS / GRID;
const R = CELL * 0.3;

const BG = "#0c0c0c";
const DIM = "#1f1f1f";
const WHITE = "#f5f5f5";
const RED = "#d71921";

// Distance from point (px, py) to segment (ax, ay)-(bx, by), in grid cells.
function distToSegment(px, py, ax, ay, bx, by) {
  const dx = bx - ax;
  const dy = by - ay;
  const len2 = dx * dx + dy * dy;
  let t = len2 === 0 ? 0 : ((px - ax) * dx + (py - ay) * dy) / len2;
  t = Math.max(0, Math.min(1, t));
  return Math.hypot(px - (ax + t * dx), py - (ay + t * dy));
}

// White catapult strokes, in grid coordinates (centers are i + 0.5).
const strokes = [
  // Base
  [4.5, 16.5, 16.5, 16.5],
  // A-frame legs
  [9.5, 11.5, 5.5, 16.5],
  [9.5, 11.5, 13.5, 16.5],
  // Throwing arm through the pivot
  [4.5, 13.5, 16.5, 7.5],
];
const STROKE_RADIUS = 0.62;

// Red projectile (dot cluster).
const ball = { x: 17.5, y: 5.5, r: 1.35 };

function dotColor(x, y) {
  if (Math.hypot(x - ball.x, y - ball.y) <= ball.r) return RED;
  for (const [ax, ay, bx, by] of strokes) {
    if (distToSegment(x, y, ax, ay, bx, by) <= STROKE_RADIUS) return WHITE;
  }
  return DIM;
}

const dots = [];
for (let j = 0; j < GRID; j++) {
  for (let i = 0; i < GRID; i++) {
    const cx = (i + 0.5) * CELL;
    const cy = (j + 0.5) * CELL;
    const color = dotColor(i + 0.5, j + 0.5);
    dots.push(`<circle cx="${cx.toFixed(1)}" cy="${cy.toFixed(1)}" r="${R.toFixed(2)}" fill="${color}"/>`);
  }
}

const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${CANVAS}" height="${CANVAS}" viewBox="0 0 ${CANVAS} ${CANVAS}">
  <rect width="${CANVAS}" height="${CANVAS}" fill="${BG}"/>
  ${dots.join("\n  ")}
</svg>
`;

writeFileSync(new URL("../app-icon.svg", import.meta.url), svg);
console.log("Wrote app-icon.svg");
