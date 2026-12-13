import * as stylex from "@stylexjs/stylex";
import { field as f } from "../src/styles/field.stylex.js";

function cls(...styles: Parameters<typeof stylex.attrs>) {
  return stylex.attrs(...styles).class ?? "";
}

type Requirement = { text: string; sources: string[] };
type Project = { name: string; ready: boolean; requirements: Requirement[] };
type Trace = Map<string, Project[]>;

// Read the engine's active grounds for each requirement, including previews.
export function readTrials(output: string): Trace {
  const trace: Trace = new Map();
  for (const row of output.trimEnd().split("\n")) {
    const [stage, name, standing, text, ...sources] = row.split("\t");
    if (!text || !["Supported", "Unsupported"].includes(standing)) throw Error("Bad field trial snapshot");
    const projects = trace.get(stage) ?? [];
    let project = projects.find((p) => p.name === name);
    if (!project) {
      project = { name, ready: standing === "Supported", requirements: [] };
      projects.push(project);
    }
    project.requirements.push({ text, sources: sources.filter(Boolean) });
    trace.set(stage, projects);
  }
  for (const { stage } of moments) {
    const projects = trace.get(stage);
    if (projects?.length !== 3 || projects.some((p) => p.requirements.length !== 3))
      throw Error(`Incomplete trial snapshot: ${stage}`);
  }
  return trace;
}

const moments = [
  {
    stage: "original",
    label: "The idea",
    title: "What does a hearing aid have to do with whales?",
    body: "A team shelved a buoy that could recognize whale calls. Its processor drew 120 mW. To last a year at sea, it needed to run on 50 mW or less.",
    detail: "Three years later, an engineer tests the same workload on a chip built for hearing aids.",
    next: "Run the comparison",
  },
  {
    stage: "chip",
    label: "The result",
    title: "Time to reopen the design.",
    body: "The chip runs the detector at 38 mW with the accuracy the team needs. The buoy’s limit was 50 mW.",
    detail:
      "The team had asked to hear when a year at sea looked possible. Their app can flag the old design for a field trial review.",
    next: "What else changed?",
  },
  {
    stage: "chip",
    label: "The connection",
    title: "One result, three designs.",
    body: "A forest recorder and a glacier monitor use the same audio module, workload and power limit. The forest team can plan a trial too.",
    detail:
      "The glacier team still needs to know if its recorder works in the cold. Open any design to see the evidence.",
    next: "Add a second result",
  },
  {
    stage: "both",
    label: "Another route",
    title: "Two ways to stay under 50 mW.",
    body: "An independent test puts the original processor at 46 mW with new firmware. It meets the same accuracy target.",
    detail:
      "No new project is ready. But the teams no longer depend on a single test. What if the chip report gets withdrawn?",
    next: "Withdraw the chip test",
  },
  {
    stage: "firmware",
    label: "A correction",
    title: "The reason changed. The decision holds.",
    body: "The lab withdrew its 38 mW report. The firmware test still stands, so both field trials keep their support.",
    detail: "One question remains. Can the glacier recorder keep working below freezing?",
    next: "Pass the cold test",
  },
  {
    stage: "cold",
    label: "The next experiment",
    title: "The third team can head out.",
    body: "The recorder passed its cold chamber test. Only the glacier team’s decision changes. The other designs never depended on this result.",
    detail: "Each team recorded what it needed. None had to predict where the answer would come from.",
    next: "Start again",
  },
  {
    stage: "without-chip",
    label: "What if",
    title: "Take away the only test.",
    body: "Before the firmware result, the chip report was the only evidence for a processor within budget. Remove it and both trial proposals lose support.",
    detail:
      "The detectors still work. The power question is open again. This preview leaves the recorded history intact.",
    next: "Return to the evidence",
  },
];

const art = [f.aid, f.buoy, f.forest, f.glacier];

function engraving(i: number, small = false) {
  return `<span aria-hidden="true" class="${cls(f.art, art[i], small && f.smallArt)}"></span>`;
}

function projectButton(project: Project, index: number, wide: boolean) {
  const count = project.requirements.filter((r) => r.sources.length).length;
  const status = project.ready ? "Ready" : index === 2 && count === 2 ? "Cold test pending" : "Waiting";
  return `<button type="button" class="${cls(f.project, wide && f.smallProject)}" data-inspect="${index}" aria-haspopup="dialog">
    ${engraving(index + 1, wide)}
    <span class="${cls(f.deviceName, f.inspectName)}">${project.name} <span aria-hidden="true" class="${cls(f.detailArrow)}">↗</span></span>
    <span class="${cls(f.count, !project.ready && f.open)}">${count}/3 ${wide ? `<span class="${cls(f.sr)}">requirements supported,</span> · ${status}` : "requirements supported"}</span>
  </button>`;
}

function closeUp(project: Project) {
  const measured = project.requirements[2].sources.length > 0;
  return `<div class="${cls(f.closeUp)}">
    <svg aria-hidden="true" viewBox="0 0 600 100" preserveAspectRatio="none" class="${cls(f.wires, measured && f.solid)}">
      <path d="M75 41H163Q173 41 173 51V64Q173 74 183 74H422Q432 74 432 64V51Q432 41 442 41H501" fill="none" stroke="currentColor" stroke-dasharray="${measured ? "none" : "5 5"}" stroke-width="1.3"/>
      <circle cx="75" cy="41" r="4"/><circle cx="501" cy="41" r="4"/>
    </svg>
    <div class="${cls(f.instrument)}">${engraving(0)}<span class="${cls(f.deviceName)}">Hearing aid</span><span class="${cls(f.count)}">Audio chip</span></div>
    <div class="${cls(f.threshold)}"><span class="${cls(f.limit)}">Limit 50 mW</span><strong class="${cls(f.measure)}">${measured ? "38" : "120"} mW</strong><span class="${cls(f.dot)}"></span>
    <span class="${cls(f.caption)}">${measured ? "Chip test" : "Original draw"}</span></div>
    ${projectButton(project, 0, false)}
  </div>`;
}

function pullback(projects: Project[], stage: string) {
  const sources = projects[0].requirements[2].sources;
  return `<div class="${cls(f.wide)}">
    <div class="${cls(f.sourceLine)}">
    ${sources.length ? sources.map((source) => `<span>${source.replace("Hearing aid chip · ", "Chip ").replace("Original hardware with new firmware · ", "Firmware ")}</span>`).join("<span>or</span>") : "No qualifying test"}
    </div>
    <div class="${cls(f.requirement)}">Audio processing ≤ 50 mW</div>
    <svg aria-hidden="true" class="${cls(f.fork)}" viewBox="0 0 600 55" preserveAspectRatio="none" fill="none" stroke="currentColor">
      <path d="M300 0V50 M100 50V33Q100 23 110 23H490Q500 23 500 33V50" stroke-width="1.3" stroke-dasharray="${sources.length ? "none" : "4 4"}"/>
      ${[100, 300, 500].map((x) => `<circle cx="${x}" cy="50" r="3" fill="currentColor"/>`).join("")}
    </svg>
    <div class="${cls(f.projects)}">${projects.map((p, i) => projectButton(p, i, true)).join("")}</div>
    <span class="${cls(f.caption)}">Requirements supported${stage === "cold" ? " · All ready for review" : ""}</span>
  </div>`;
}

export function fieldStory(trace: Trace, arrow: string, back: string) {
  return `<section class="${cls(f.story)}" id="discovery" aria-label="Interactive field study">
    <div class="${cls(f.ruler)}">
      <span class="${cls(f.tag)}">Fig. 01 <span class="${cls(f.slash)}">/</span> Illustrative scenario</span>
      <span class="${cls(f.tag)}" data-position>01 / 06</span>
    </div>
    <div class="${cls(f.stage)}">
      ${moments
        .map(({ stage, title, label, body, detail }, i) => {
          const projects = trace.get(stage)!;
          return `<div class="${cls(f.scene)}" data-scene="${i}" ${i ? "hidden" : ""}>
          <div class="${cls(f.notes)}">
            <h2 class="${cls(f.h2)}">${title}</h2>
            <p class="${cls(f.para)}">${body}</p>
            <p class="${cls(f.para)}">${detail}</p>
          </div>
          <div class="${cls(f.plate)}" role="group" aria-label="${label}">
            ${i < 2 ? closeUp(projects[0]) : pullback(projects, stage)}
          </div>
        </div>`;
        })
        .join("")}
      <div class="${cls(f.controls)}">
        <button data-prev aria-label="Previous step" class="${cls(f.prev)}" disabled>${back}</button>
        <button data-next class="${cls(f.next)}"><span>${moments[0].next}</span> ${arrow}</button>
        <button data-preview class="${cls(f.preview)}" hidden>What if we lost the chip test?</button>
      </div>
    </div>
    <div aria-live="polite" aria-atomic="true" class="${cls(f.sr)}" data-announcement></div>
    <noscript><a href="/docs/field-trials/">Read the full scenario in the guide ↗</a></noscript>
    <script type="application/json" id="trial-data">${JSON.stringify(moments.map(({ stage, label, next }) => ({ label, next, projects: trace.get(stage) }))).replaceAll("<", "\\u003c")}</script>
    <dialog id="evidence" aria-labelledby="project-name" class="${cls(f.dialog)}">
      <div class="${cls(f.ruler)}"><span class="${cls(f.tag)}">Evidence record</span><button aria-label="Close evidence" class="${cls(f.dismiss)}">×</button></div>
      <h2 id="project-name" class="${cls(f.h2)}"></h2>
      <p data-result class="${cls(f.para)}"></p>
      <ul class="${cls(f.reasons)}"></ul>
      <a href="/docs/field-trials/" class="${cls(f.preview)}">Read the original design ↗</a>
    </dialog>
  </section>`;
}
