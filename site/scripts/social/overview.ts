import { story } from "../../public/story.js";
import { disc, ink, orange, paper, stream, surface, type Pen, type Point } from "./art";

export const duration = 22;
type Graph = boolean[][];
const points: Point[] = [
  [640, 175],
  [640, 355],
  [640, 535],
  [863, 265],
  [863, 445],
  [1090, 355],
];
const opening = { mask: 7, pending: false };

// Each edit uses the homepage's source mask. Let the change travel from
// evidence to claims before revealing the new decision.
const edits = [2.7, 3.35, 6.9, 11.2, 16, 18.2];
const copy = [
  [0, "What has to\nbe true?", "This decision needs\nboth claims."],
  [edits[0], "Evidence\narrives.", "Source A supports claim 1."],
  [4.7, "One claim\nisn’t enough.", "Claim 2 still needs evidence."],
  [edits[2], "A new source\narrives.", "C supports claim 2."],
  [8.6, "Now we\ncan act.", "Both claims have support."],
  [edits[3], "B backs\nclaim 1 too.", "Either A or B is enough\nfor this claim."],
  [14.4, "Withdraw A.", "Does the decision still hold?"],
  [edits[5], "The decision\nstill holds.", "B is now essential.\nOnly B supports claim 1."],
] as const;

function state(step: number, graph: Graph) {
  const { mask, pending } = story[step] ?? opening;
  const evidence = [1, 2, 4].map((bit) => !(mask & bit));
  const results = graph[mask].map((value) => value && !pending);
  return [...evidence, ...results];
}

function ease(t: number) {
  const p = Math.min(1, Math.max(0, t));
  return p * p * (3 - 2 * p);
}

function text(c: Pen, value: string, x: number, y: number, size: number, color = ink) {
  c.fillStyle = color;
  c.font = `500 ${size}px Geist`;
  c.letterSpacing = `-${size * 0.045}px`;
  c.fillText(value, x, y);
}

function narration(c: Pen, t: number) {
  const i = copy.findLastIndex(([start]) => t >= start);
  const [start, title, detail] = copy[i];
  const next = copy[i + 1]?.[0] ?? Infinity;
  const enter = i === 0 ? 1 : ease((t - start) / 0.24);
  c.save();
  c.globalAlpha = enter * ease((next - t) / 0.16);
  c.translate(0, 10 * (1 - enter));
  const lines = title.split("\n");
  const size = 72;
  lines.forEach((s, j) => text(c, s, 59, 308 + (j - lines.length + 2) * size, size));
  detail.split("\n").forEach((s, j) => text(c, s, 62, 455 + j * 40, 35, "#545450"));
  c.restore();
}

function node(c: Pen, index: number, active: number, pulse: number) {
  const [x, y] = points[index];
  const decision = index === 5;
  const r = decision ? 37 : 30;
  const color = decision ? orange : ink;
  disc(c, x, y, r + 6, paper);
  disc(c, x, y, r, "#aaa9a4");
  disc(c, x, y, r - 2.6, paper);
  c.save();
  if (pulse > 0 && pulse < 1) {
    c.globalAlpha = 1 - pulse;
    c.lineWidth = 2.4;
    c.strokeStyle = color;
    c.beginPath();
    c.arc(x, y, r + 7 + 21 * pulse, 0, Math.PI * 2);
    c.stroke();
  }
  c.globalAlpha = active;
  disc(c, x, y, r, color);
  c.textAlign = "center";
  if (decision) {
    c.strokeStyle = paper;
    c.lineWidth = 5.5;
    c.lineCap = c.lineJoin = "round";
    c.beginPath();
    c.moveTo(x - 15, y);
    c.lineTo(x - 4, y + 11);
    c.lineTo(x + 17, y - 11);
    c.stroke();
  } else {
    c.globalAlpha = 1;
    text(c, "ABC12"[index], x, y + 12, 35, active > 0.5 ? paper : "#85857f");
  }
  c.restore();
}

export function overview(t: number, phase: number, graph: Graph) {
  const { c, canvas } = surface(true);
  text(c, "A Rust library for reasoning", 64, 135, 26, "#545450");
  const step = edits.findLastIndex((start) => t >= start);
  const elapsed = t - (edits[step] ?? 0);
  const prev = state(step - 1, graph),
    now = state(step, graph);
  const mix = (i: number, progress: number) =>
    Number(prev[i]) + (Number(now[i]) - Number(prev[i])) * progress;

  c.save();
  c.textAlign = "center";
  for (const [i, label] of ["Evidence", "Claims", "Decision"].entries()) {
    const x = points[[0, 3, 5][i]][0];
    text(c, label, x, 90, 32);
    c.setLineDash([2, 6]);
    c.strokeStyle = "#b9b9b4";
    c.beginPath();
    c.moveTo(x, 119);
    c.lineTo(x, 572);
    c.stroke();
  }
  c.restore();

  for (const [from, to] of [
    [0, 3],
    [1, 3],
    [2, 4],
    [3, 5],
    [4, 5],
  ]) {
    const a = points[from],
      b = points[to];
    const output = to === 5;
    const was = prev[from] && prev[to],
      is = now[from] && now[to];
    const delay = output ? 1 : step === 1 ? 0 : 0.25;
    const progress = ease((elapsed - delay) / 0.58);
    c.strokeStyle = "#d5d5cf";
    c.lineWidth = 2;
    c.beginPath();
    c.moveTo(...a);
    c.lineTo(...b);
    c.stroke();
    if (!was && !is) continue;
    c.save();
    if (was !== is) {
      const cut = a[0] + progress * (b[0] - a[0]);
      c.beginPath();
      c.rect(is ? a[0] : cut, 0, is ? cut - a[0] : b[0] - cut, 630);
      c.clip();
    }
    stream(c, a, b, 58, 0, output ? orange : ink, phase * 3, 1);
    c.restore();
  }

  for (let i = 0; i < points.length; i++) {
    const delay = i < 3 ? 0 : i === 5 ? 1.48 : step === 1 ? 0.48 : 0.74;
    const age = elapsed - delay;
    // Trace B → claim 1 → decision without switching any of them off.
    const trace = step === story.length - 1 && [1, 3, 5].includes(i);
    const pulse = trace || prev[i] !== now[i] ? age / 1.05 : 0;
    node(c, i, mix(i, ease(age / 0.27)), pulse);
  }
  narration(c, t);
  return canvas;
}
