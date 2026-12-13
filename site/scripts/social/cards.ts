import { paint } from "./art";
import { cardPath, films } from "../../src/data/sharing";

type Page = { title: string; slug: string };

export async function renderCards(
  out: string,
  chapters: Page[],
  cases: (Page & { topic: string; year: string })[],
) {
  const cards = [
    { path: "/", title: "The future has\ndependencies.", caption: "A Rust library for reasoning" },
    { path: "/examples/", title: "What had to\nbe true?", caption: "Historical examples" },
    ...chapters.map(({ slug, title }) => ({
      path: `/docs/${slug}/`,
      title,
      caption: "Rust library · Guide",
    })),
    ...cases.map(({ slug, title, year, topic }) => ({
      path: `/examples/${slug}/`,
      title: slug === "uber" ? "Why Uber\nbecame\npossible" : title,
      caption:
        slug === "orbit"
          ? "Project Suncatcher"
          : slug === "uber"
            ? "San Francisco · 2005–10"
            : topic + " · " + year,
    })),
  ];
  for (const { path, title, caption } of cards) {
    const canvas = paint({ title, caption, path: films[path] ?? path });
    await Bun.write(out + cardPath(path), canvas.toBuffer("image/png"));
  }
}
