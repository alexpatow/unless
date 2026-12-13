import { createCanvas, GlobalFonts, loadImage, type SKRSContext2D } from "@napi-rs/canvas";
import { resolve } from "node:path";

const site = resolve(import.meta.dir, "../..");
const font = (file: string, name: string) => {
  if (!GlobalFonts.registerFromPath(resolve(site, "node_modules/@fontsource" + file), name)) {
    throw Error("Missing font " + name);
  }
};
font("-variable/geist/files/geist-latin-wght-normal.woff2", "Geist");
font("/ibm-plex-mono/files/ibm-plex-mono-latin-400-normal.woff2", "Plex");
const logo = await loadImage(
  Buffer.from(
    (await Bun.file(site + "/public/mark.svg").text()).replace("<svg ", '<svg width="144" height="128" '),
  ),
);
export const paper = "#fcfcfa",
  ink = "#181817",
  orange = "#f04b19";
export type Point = [number, number];
export type Pen = SKRSContext2D;
export type Scene = {
  title: string;
  caption: string;
  path: string;
  phase?: number;
  signals?: number[];
  outcome?: number;
};

export function disc(c: Pen, x: number, y: number, radius: number, color: string) {
  c.fillStyle = color;
  c.beginPath();
  c.arc(x, y, radius, 0, Math.PI * 2);
  c.fill();
}

// A bundle of fine trajectories pinches to a point at each dependency.
// Each particle has a stable phase so a still and a film frame match.
export function stream(
  c: Pen,
  a: Point,
  b: Point,
  spread: number,
  bend: number,
  color: string,
  time: number,
  strength: number,
) {
  const tau = Math.PI * 2;
  const [x, y] = a,
    [u, v] = b;
  const width = u - x;
  for (let i = 0; i < 54; i++) {
    const s = i / 26.5 - 1;
    const angle = 2.4 * i;
    const bow = Math.sin(s * 3.1 + time * tau) * 0.42;
    // Keep diagonal strands between their endpoints. Fan across the
    // horizontal axis so the bundle cannot turn back over a source.
    const diagonal = Math.abs(v - y) > 75;
    const f = diagonal ? y + (v - y) * (0.16 + 0.12 * s) : y + bend + spread * (s + bow);
    const g = diagonal ? v - (v - y) * (0.16 - 0.12 * s) : v - bend + spread * (s * 0.8 - bow);
    const lean = diagonal ? -0.15 * s + 0.045 * bow : 0.135 * s;
    const left = 0.42 + lean,
      right = 0.58 + lean;
    c.globalAlpha = (0.17 + 0.13 * (1 - Math.abs(s))) * (0.09 + 0.91 * strength);
    c.strokeStyle = color;
    c.lineWidth = i % 8 ? 0.78 : 1.25;
    c.beginPath();
    c.moveTo(x, y);
    c.bezierCurveTo(x + width * left, f, x + width * right, g, u, v);
    c.stroke();
    if (strength < 0.01) continue;
    c.fillStyle = color;
    c.globalAlpha = strength * 0.83;
    for (let j = 0; j < 6; j++) {
      const t = (time * (1 + (i % 2)) + i * 0.618033 + j * 0.173) % 1;
      const r = 1 - t,
        p = 3 * t * r * r,
        q = 3 * t * t * r;
      const dx = x + width * (left * p + right * q + t * t * t);
      const dy = r * r * r * y + p * f + q * g + t * t * t * v;
      const size = i % 7 === 0 ? 2.6 : 1.65;
      const scatter = Math.sin(j * 1234 + angle) * r * t * 35;
      c.fillRect(dx + (diagonal ? scatter : 0), dy + (diagonal ? 0 : scatter), size, size);
    }
  }
  c.globalAlpha = 1;
}

function graph(c: Pen, scene: Scene) {
  const phase = scene.phase ?? 0;
  const seed = [...scene.path].reduce((n, ch) => n + ch.charCodeAt(0), 0);
  const twist = Math.sin(seed) * 34;
  const strengths = scene.signals ?? [1, 1, 1];
  const output = scene.outcome ?? 1;
  const sources: Point[] = [
    [675, 118],
    [675, 315],
    [675, 512],
  ];
  const orbit = scene.path === "orbit";
  const joint: Point = [893, orbit ? 212 : 315 + twist];
  const end: Point = [1104, 315 - twist * 0.65];
  c.save();
  c.strokeStyle = "#c6c6c0";
  c.setLineDash([2, 6]);
  for (const x of [sources[0][0], joint[0], end[0]]) {
    c.beginPath();
    c.moveTo(x, 61);
    c.lineTo(x, 569);
    c.stroke();
  }
  c.setLineDash([]);
  sources.forEach((p, i) => {
    const dir = (i / (sources.length - 1) - 0.5) * 2;
    if (orbit && i === 2) stream(c, p, end, 74, 45, orange, phase, strengths[i]);
    else stream(c, p, joint, dir === 0 ? 54 : 72, -dir * 20, ink, phase, strengths[i]);
  });
  stream(c, joint, end, 107, twist, orange, phase, output);
  function node([x, y]: Point, active: number, primary = false) {
    const color = primary ? orange : ink;
    const radius = primary ? 23 : 15;
    disc(c, x, y, radius + 6, paper);
    disc(c, x, y, radius, color);
    disc(c, x, y, (radius - 2.5) * (1 - active), paper);
    if (primary) {
      c.strokeStyle = orange;
      c.lineWidth = 1.5;
      c.beginPath();
      c.arc(x, y, radius + 9, 0, Math.PI * 2);
      c.stroke();
    }
  }
  sources.forEach((p, i) => node(p, strengths[i]));
  node(joint, orbit ? Math.min(strengths[0], strengths[1]) : output);
  node(end, output, true);
  c.restore();
}

function type(c: Pen, text: string, x: number, y: number, size: number, mono = false) {
  c.font = mono ? `400 ${size}px Plex` : `500 ${size}px Geist`;
  c.letterSpacing = mono ? "0px" : `-${size * 0.049}px`;
  c.fillStyle = ink;
  c.fillText(text, x, y);
}

function headline(c: Pen, value: string) {
  for (let size = 78; size >= 42; size--) {
    c.font = `500 ${size}px Geist`;
    c.letterSpacing = `-${size * 0.049}px`;
    const lines: string[] = [];
    for (const row of value.split("\n")) {
      let line = "";
      for (const word of row.split(" ")) {
        const next = line ? line + " " + word : word;
        if (line && c.measureText(next).width > 535) {
          lines.push(line);
          line = word;
        } else line = next;
      }
      lines.push(line);
    }
    if (lines.length > 3 || lines.some((l) => c.measureText(l).width > 535)) continue;
    lines.forEach((line, i) => type(c, line, 59, 314 + size * (0.32 + i - (lines.length - 1) / 2), size));
    return;
  }
  throw Error("Headline too long: " + value);
}

export function surface(film: boolean) {
  const canvas = createCanvas(film ? 1920 : 1200, film ? 1080 : 630);
  const c = canvas.getContext("2d");
  c.fillStyle = paper;
  c.fillRect(0, 0, canvas.width, canvas.height);
  if (film) {
    c.scale(1.6, 1.6);
    c.translate(0, 22.5);
  }
  c.drawImage(logo, 64, 59, 44, 39);
  type(c, "Unless", 120, 94, 46);
  return { canvas, c };
}

export function paint(scene: Scene, film = false) {
  const { canvas, c } = surface(film);
  graph(c, scene);
  headline(c, scene.title);
  type(c, scene.caption, 64, 566, film ? 28 : 23, true);
  return canvas;
}
