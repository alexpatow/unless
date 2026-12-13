import { resolve } from "node:path";
import { mkdirSync } from "node:fs";
import { paint } from "./art";

const directory = resolve(import.meta.dir, "../../public/videos");
mkdirSync(directory, { recursive: true });

// Seconds, headline, source strengths, conclusion. The loop ends on its first frame.
type Beat = [number, string, number[], number];
const films: Record<string, Beat[]> = {
  unless: [
    [0, "The future has\ndependencies.", [1, 1], 1],
    [2.4, "What must\nbe true?", [0, 0], 0],
    [4.6, "One source\nsupports\na claim.", [1, 0], 1],
    [7.2, "A second\nsource\nconfirms it.", [1, 1], 1],
    [9.6, "Remove the\nfirst source.", [0, 1], 1],
    [12, "The decision\nstill holds.", [0, 1], 1],
    [14.5, "Now the last\nsource is\nessential.", [0, 0], 0],
    [17, "The future has\ndependencies.", [1, 1], 1],
  ],
  uber: [
    [0, "Why Uber\nbecame\npossible", [1, 1, 1], 1],
    [2.5, "35% of cabs\ndispatched\nnever arrived.", [1, 0, 0], 0],
    [5.8, "Then came\nthe App Store.", [1, 1, 0], 0],
    [8.3, "And GPS on\nthe iPhone.", [1, 1, 1], 1],
    [10.8, "A pilot was\nworth trying.", [1, 1, 1], 1],
    [13.3, "Would riders\nkeep paying\na premium?", [1, 1, 1], 1],
    [16.4, "Why Uber\nbecame\npossible", [1, 1, 1], 1],
  ],
  orbit: [
    [0, "Data centers\nin space?", [1, 1, 1], 1],
    [2.4, "A computer\nran aboard\nthe ISS.", [1, 0, 0], 0],
    [5.1, "An optical link\nworked in\nthe lab.", [1, 1, 0], 0],
    [8, "But cheap\nlaunches are\na forecast.", [1, 1, 1], 1],
    [11, "Remove that\nassumption.", [1, 1, 0], 0],
    [13.5, "The tests hold.\nThe cost case\ndoesn’t.", [1, 1, 0], 0],
    [16.5, "Data centers\nin space?", [1, 1, 1], 1],
  ],
};

function caption(name: string, index: number) {
  if (name === "uber")
    return (
      [
        "San Francisco · 2005–10",
        "San Francisco · 2005",
        "Apple · July 2008",
        "iPhone 3G · July 2008",
        "San Francisco · 2010",
        "An open question",
      ][index] ?? "San Francisco · 2005–10"
    );
  if (name === "orbit")
    return (
      [
        "Project Suncatcher",
        "Spaceborne Computer-1",
        "Google · 800 Gbps each way",
        "Below $200/kg · scenario",
        "Launch cost sensitivity",
        "Two separate claims",
      ][index] ?? "Project Suncatcher"
    );
  return index === 0 || index === 7 ? "A Rust library for reasoning" : "Evidence → Claim → Decision";
}

for (const [name, beats] of Object.entries(films)) {
  if (process.argv[2] && process.argv[2] !== name) continue;
  const fps = 24;
  const frames = Math.round((beats.at(-1)![0] + 1.2) * fps);
  const target = resolve(directory, name + ".mp4");
  const encoder = Bun.spawn(
    [
      process.env.FFMPEG || "ffmpeg",
      "-v",
      "error",
      "-y",
      "-f",
      "rawvideo",
      "-pix_fmt",
      "rgba",
      "-s",
      "1920x1080",
      "-framerate",
      String(fps),
      "-i",
      "pipe:0",
      "-an",
      "-vf",
      "scale=1280:720:flags=lanczos",
      "-c:v",
      "libx264",
      "-pix_fmt",
      "yuv420p",
      "-preset",
      "fast",
      "-crf",
      "22",
      "-movflags",
      "+faststart",
      target,
    ],
    { stdin: "pipe", stderr: "inherit" },
  );
  for (let frame = 0; frame < frames; frame++) {
    const t = frame / fps;
    const i = beats.findLastIndex(([start]) => start <= t);
    const [start, title, signals, outcome] = beats[i];
    const previous = beats[Math.max(i - 1, 0)];
    const mix = (a: number, b: number, delay = 0) => {
      const progress = Math.min(1, Math.max(0, (t - start - delay) / 0.55));
      return a + (b - a) * progress * progress * (3 - 2 * progress);
    };
    const canvas = paint(
      {
        title,
        caption: caption(name, i),
        path: name,
        phase: (frame / frames) * 2,
        signals: signals.map((v, j) => mix(previous[2][j], v)),
        outcome: mix(previous[3], outcome, 0.26),
      },
      true,
    );
    encoder.stdin.write(canvas.data());
    await encoder.stdin.flush();
    if (frame % 24 === 0) Bun.gc(false);
  }
  encoder.stdin.end();
  if (await encoder.exited) throw Error("Encoding failed for " + target);
  console.log(target);
}
