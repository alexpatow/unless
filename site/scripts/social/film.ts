import { resolve } from "node:path";
import { mkdirSync } from "node:fs";
import { paint } from "./art";
import { overview, duration } from "./overview";

const directory = resolve(import.meta.dir, "../../public/videos");
mkdirSync(directory, { recursive: true });

// Seconds, headline, source strengths, conclusion. The loop ends on its first frame.
type Beat = [number, string, number[], number];
const films: Record<string, Beat[]> = {
  uber: [
    [0, "How big could\nUber get?", [1, 1, 1], 1],
    [2.5, "A black car.\nUp to twice\nthe cab fare.", [1, 0, 0], 0],
    [5.8, "Busy nights.\nToo few cars.", [1, 1, 0], 0],
    [8.3, "Then a record\nweek for trips.", [1, 1, 1], 1],
    [10.8, "Who’s missing\nfrom that\nnumber?", [1, 1, 1], 1],
    [13.3, "Everyone who\nsaw zero cars\nand gave up.", [1, 1, 1], 1],
    [16.4, "How big could\nUber get?", [1, 1, 1], 1],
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
        "San Francisco · July 2010",
        "TechCrunch · July 2010",
        "UberCab · September 2010",
        "Uber · October 2010",
        "Completed trips",
        "What would you ask for next?",
      ][index] ?? "San Francisco · July 2010"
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
  throw Error("Unknown film " + name);
}

const fps = 24;
async function encode(
  name: string,
  seconds: number,
  draw: (time: number, phase: number) => ReturnType<typeof paint>,
) {
  const frames = Math.round(seconds * fps);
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
    const canvas = draw(t, frame / frames);
    encoder.stdin.write(canvas.data());
    await encoder.stdin.flush();
    if (frame % 24 === 0) Bun.gc(false);
  }
  encoder.stdin.end();
  if (await encoder.exited) throw Error("Encoding failed for " + target);
  console.log(target);
}

const selected = process.argv[2];
if (!selected || selected === "unless") {
  const { graph } = await Bun.file(resolve(import.meta.dir, "../../.generated/guide.json")).json();
  await encode("unless", duration, (time, phase) => overview(time, phase, graph));
}
for (const [name, beats] of Object.entries(films)) {
  if (selected && selected !== name) continue;
  await encode(name, beats.at(-1)![0] + 1.2, (t, phase) => {
    const i = beats.findLastIndex(([start]) => start <= t);
    const [start, title, signals, outcome] = beats[i];
    const previous = beats[Math.max(i - 1, 0)];
    const mix = (a: number, b: number, delay = 0) => {
      const progress = Math.min(1, Math.max(0, (t - start - delay) / 0.55));
      return a + (b - a) * progress * progress * (3 - 2 * progress);
    };
    return paint(
      {
        title,
        caption: caption(name, i),
        path: name,
        phase: phase * 2,
        signals: signals.map((v, j) => mix(previous[2][j], v)),
        outcome: mix(previous[3], outcome, 0.26),
      },
      true,
    );
  });
}
