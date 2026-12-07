// Draws the FAST Pinball and Frontbox logos as pixel art at the DMD's 128x32, FAST on the left half and Frontbox on
// the right, to src/assets/dmd/fast-frontbox-logos.png. Drawn rather than scaled down from the full logos, so every pin,
// letter and star lands on whole pixels.
//
//   node scripts/draw-logos.mjs
//
// Needs ffmpeg, which turns the pixels into the PNG.
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const W = 128, H = 32;
const px = new Uint8Array(W * H * 4);
for (let i = 0; i < W * H; i++) px[i * 4 + 3] = 255; // opaque black

const set = (x, y, [r, g, b]) => {
  if (x < 0 || y < 0 || x >= W || y >= H) return;
  const i = (y * W + x) * 4;
  px[i] = r; px[i + 1] = g; px[i + 2] = b; px[i + 3] = 255;
};
const rect = (x0, y0, x1, y1, c) => { for (let y = y0; y <= y1; y++) for (let x = x0; x <= x1; x++) set(x, y, c); };
const outline = (x0, y0, x1, y1, c) => {
  for (let x = x0; x <= x1; x++) { set(x, y0, c); set(x, y1, c); }
  for (let y = y0; y <= y1; y++) { set(x0, y, c); set(x1, y, c); }
};
// a shape given by a coverage test, filled where more than half of a pixel's 4x4 samples are inside
const shape = (inside, x0, y0, x1, y1, c) => {
  for (let y = y0; y <= y1; y++) for (let x = x0; x <= x1; x++) {
    let n = 0;
    for (let sy = 0; sy < 4; sy++) for (let sx = 0; sx < 4; sx++) n += inside(x + (sx + 0.5) / 4, y + (sy + 0.5) / 4);
    if (n > 8) set(x, y, c);
  }
};
// glyphs as rows of 1s, drawn from their top left
const glyph = (rows, x, y, c) => rows.forEach((row, dy) => [...row].forEach((bit, dx) => bit === "1" && set(x + dx, y + dy, c)));
const word = (glyphs, x, y, gap, colorOf) => {
  glyphs.forEach(([rows, dy = 0], i) => {
    glyph(rows, x, y + dy, colorOf(i));
    x += rows[0].length + gap;
  });
};

// ---- FAST Pinball, x 0-63 ----
const ORANGE = [232, 74, 42];
const WHITE = [255, 255, 255];
const CHIP = [7, 6, 26, 25];
rect(...CHIP, ORANGE);
for (let i = 0; i < 6; i++) {
  const x = 9 + i * 3, y = 8 + i * 3;
  rect(x, 3, x, 5, ORANGE); rect(x, 26, x, 28, ORANGE); // top and bottom pins
  rect(4, y, 6, y, ORANGE); rect(27, y, 29, y, ORANGE); // left and right pins
}
outline(9, 8, 24, 23, WHITE);
// the flipper, from the outline's lower left up toward the ball, tapering
const flipper = (x, y) => {
  const [ax, ay, bx, by] = [10.5, 22.5, 17, 16.5];
  const [dx, dy] = [bx - ax, by - ay];
  const t = Math.max(0, Math.min(1, ((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy)));
  const [cx, cy] = [ax + t * dx, ay + t * dy];
  return Math.hypot(x - cx, y - cy) <= 2.7 - 1.2 * t;
};
shape(flipper, 9, 12, 22, 23, WHITE);
shape((x, y) => Math.hypot(x - 21.5, y - 11) <= 2.3, 18, 8, 24, 15, WHITE);

const FAST = {
  F: ["111111", "111111", "110000", "110000", "110000", "110000", "111110", "111110", "110000", "110000", "110000", "110000", "110000", "110000"],
  A: ["011110", "111111", "110011", "110011", "110011", "110011", "110011", "111111", "111111", "110011", "110011", "110011", "110011", "110011"],
  S: ["011111", "111111", "110000", "110000", "110000", "111110", "011111", "000011", "000011", "000011", "000011", "000011", "111111", "111110"],
  T: ["111111", "111111", "001100", "001100", "001100", "001100", "001100", "001100", "001100", "001100", "001100", "001100", "001100", "001100"],
};
word([FAST.F, FAST.A, FAST.S, FAST.T].map((g) => [g]), 33, 6, 1, () => WHITE);
const SMALL = {
  P: ["111", "101", "111", "100", "100"],
  I: ["111", "010", "010", "010", "111"],
  N: ["101", "111", "111", "111", "101"],
  B: ["110", "101", "110", "101", "110"],
  A: ["010", "101", "111", "101", "101"],
  L: ["100", "100", "100", "100", "111"],
};
word([..."PINBALL"].map((l) => [SMALL[l]]), 33, 23, 1, () => ORANGE);

// ---- Frontbox, x 64-127: the logo's starry navy screen, with the name leaning as it does ----
const NAVY = [26, 42, 96];
const RING = [96, 104, 140];
const CREAM = [240, 226, 188];
const BOX = [224, 120, 48];
rect(66, 1, 125, 30, NAVY);
// the faint ring behind the name, as on the logo
shape((x, y) => Math.abs(Math.hypot(x - 96, y - 16) - 13) <= 0.5, 66, 1, 125, 30, RING);
for (const [x, y] of [[69, 4], [122, 5], [71, 26], [120, 25], [84, 3], [108, 28], [116, 9], [75, 20], [101, 3], [89, 28]]) set(x, y, CREAM);
const FRONTBOX = {
  F: ["11111", "11111", "11000", "11000", "11110", "11110", "11000", "11000", "11000"],
  r: ["1111", "1111", "1100", "1100", "1100", "1100"],
  o: ["01110", "11011", "11011", "11011", "11011", "01110"],
  n: ["11110", "11111", "11011", "11011", "11011", "11011"],
  t: ["0110", "0110", "1111", "1111", "0110", "0110", "0110", "0111"],
  b: ["11000", "11000", "11000", "11110", "11111", "11011", "11011", "11111", "11110"],
  x: ["11011", "11011", "01110", "01110", "11011", "11011"],
};
// each letter's offset down from the top of the capitals, which are 9 rows
const letters = [["F", 0], ["r", 3], ["o", 3], ["n", 3], ["t", 1], ["b", 0], ["o", 3], ["x", 3]];
// leaning: a row moves a pixel right for every 3 rows above the baseline
const LEAN = 3;
const lean = (row) => Math.floor((8 - row) / LEAN);
const width = letters.reduce((sum, [l]) => sum + FRONTBOX[l][0].length, 0) + letters.length - 1 + lean(0);
const top = 11;
let x = 66 + Math.round((60 - width) / 2);
letters.forEach(([l, dy], i) => {
  const rows = FRONTBOX[l];
  rows.forEach((row, r) => [...row].forEach((bit, dx) => {
    if (bit === "1") set(x + dx + lean(dy + r), top + dy + r, i < 5 ? CREAM : BOX);
  }));
  x += rows[0].length + 1;
});

const raw = path.join(os.tmpdir(), "fast-frontbox-logos.raw");
const out = path.join(path.dirname(fileURLToPath(import.meta.url)), "../src/assets/dmd/fast-frontbox-logos.png");
fs.writeFileSync(raw, px);
execFileSync("ffmpeg", ["-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgba", "-s", `${W}x${H}`, "-i", raw, out]);
fs.rmSync(raw);
console.log(out);
