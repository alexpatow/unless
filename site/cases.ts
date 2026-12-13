// The historical record and the modeling decisions are intentionally separate.
// Each section is paired with one block of a runnable Rust program.
export const cases = [
  {
    slug: "ingenuity",
    question: "What’s still missing?",
    lesson:
      "Give a decision two requirements with support_if. Watch it become possible when a flight report satisfies the last one.",
    year: "2021",
    topic: "Discovery",
    title: "A second mission for Ingenuity",
    summary: "Flying on Mars was possible. What had to happen before the helicopter could start scouting?",
    method: "support_if",
    steps: [
      {
        title: "A new job for the helicopter",
        text: "Ingenuity went to Mars to prove it could fly. By April, NASA saw a chance to find out how a helicopter could help a rover explore. [JPL described the change of plan](https://www.jpl.nasa.gov/news/nasas-ingenuity-helicopter-to-begin-new-demonstration-phase/).",
        model:
          "We model the transition with two requirements. The team has a plan for the next phase and the helicopter has reached its new airfield. One call to `support_if` requires both.",
      },
      {
        title: "April 30 · The plan",
        text: "Perseverance was ahead of schedule, and its science team would be working nearby. [NASA announced the new phase](https://www.jpl.nasa.gov/news/nasas-ingenuity-helicopter-to-begin-new-demonstration-phase/) with two transition flights still to complete.",
        model:
          "Record the announcement and watch the transition. The plan has support. The move is still ahead, so the combined claim is `Unsupported`.",
      },
      {
        title: "May 7 · The landing",
        text: "On its fifth flight, Ingenuity flew 129 metres south and landed at another airfield for the first time. [JPL marked the flight as the transition to the new phase](https://www.jpl.nasa.gov/news/nasas-ingenuity-mars-helicopter-completes-first-one-way-trip/).",
        model:
          "Add the landing report once. The watch on the next phase fires, and `change.path` leads back to the relocation. The April answer is still available through `explain_at`.",
      },
    ],
  },
  {
    slug: "cern",
    question: "Which sources are essential?",
    lesson:
      "Call critical_evidence before and after a second experiment reports the same finding. Both times the claim holds. Only the first time does it depend on a single source.",
    year: "2012",
    topic: "Corroboration",
    title: "Two experiments, one new particle",
    summary: "What changes when a second experiment at CERN supports the same finding?",
    method: "critical_evidence",
    steps: [
      {
        title: "July 4 · A shared finding",
        text: "At [a seminar at CERN](https://home.cern/cern-experiments-observe-particle-consistent-with-long-sought-higgs-boson/), two teams presented evidence for a new particle around 125–126 GeV. Establishing its precise properties would take further work.",
        model:
          "Watch the narrow claim that a new particle was observed in this range. We enter the two results one at a time to see what each contributes. Both teams announced their findings that day.",
      },
      {
        title: "The ATLAS result",
        text: "The [ATLAS paper](https://arxiv.org/abs/1207.7214) reports a neutral boson with a measured mass of 126.0 GeV, with uncertainties from the data and the measurement process.",
        model:
          "Accept this report as one reason. The claim gains support. At this point `critical_evidence` returns the ATLAS reason because removing it would leave the model with no supporting observation.",
      },
      {
        title: "The CMS result",
        text: "In a separate detector, [the CMS team](https://arxiv.org/abs/1207.7235) also saw a new particle. Its mass estimate was 125.3 GeV.",
        model:
          "Give the second report its own reason. The watch sees new grounds while the standing stays `Supported`. A reader tracking changes in standing alone would get one alert. Neither individual report is critical anymore under our rule that either one suffices.",
      },
    ],
  },
  {
    slug: "netflix",
    question: "What did we believe at the time?",
    lesson:
      "Save the forecast, record the actual result, then use explain_at to recover the case an analyst saw in January.",
    year: "2022",
    topic: "Monitoring",
    title: "The quarter Netflix missed its forecast",
    summary:
      "How do you update a growth assumption while keeping the reasoning behind the original forecast?",
    method: "oppose",
    steps: [
      {
        title: "January 20 · The forecast",
        text: "Netflix [forecast a net gain of 2.5 million paid memberships](https://www.sec.gov/Archives/edgar/data/1065280/000106528022000035/ex991_q421.htm) for the first quarter of 2022.",
        model:
          "An analyst uses the forecast as a threshold. We give that expectation one reason and save the January explanation. `Supported` means the analyst has a reason to expect the gain. The result is still unknown.",
      },
      {
        title: "April 19 · The result",
        text: "Netflix [reported a net loss of 200,000 paid memberships](https://www.sec.gov/Archives/edgar/data/1065280/000106528022000144/ex991_q122.htm). Even excluding the impact of suspending service in Russia, the net gain would have been 500,000.",
        model:
          "The application compares the reported figure with the target. It records an opposing reason. While the forecast and the result both count, the engine reports `Contested`.",
      },
      {
        title: "Which number counts?",
        text: "An analyst can still trace a January decision back to the guidance available at the time. The same guidance has a different role once the quarter is over.",
        model:
          "Our review rule gives the actual result precedence. We undercut the use of the forecast for this quarter. The opposing reason remains, so the claim becomes `Refuted`. Those two edits are our model of the review.",
      },
    ],
  },
  {
    slug: "bicep2",
    question: "Can you keep the observation?",
    lesson:
      "Use undercut to challenge the inference from a signal to its cause. Check what survives when the inference falls away.",
    year: "2014–15",
    topic: "Reassessment",
    title: "What BICEP2 saw in the sky",
    summary: "When galactic dust could explain the signal, which part of the original finding still held?",
    method: "undercut",
    steps: [
      {
        title: "2014 · A pattern in the sky",
        text: "The [BICEP2 team measured excess B-mode polarization](https://arxiv.org/abs/1403.3985). One possible origin was gravitational waves from the early universe. The published paper also left room for dust to explain the entire excess.",
        model:
          "Give the measurement and its interpretation separate claims. We model one provisional inference under the initial dust estimates. A reason can count while its conclusion remains uncertain.",
      },
      {
        title: "How much depends on dust?",
        text: "What would be left if a reviewer stopped relying on those estimates? This is a question we can ask of the model before reading the later result.",
        model:
          "Pass the inference to `what_if_withdraw`. The interpretation loses its only support in the preview. The live explanation stays the same and the watch stays quiet.",
      },
      {
        title: "2015 · A wider view",
        text: "The [joint analysis with Keck and Planck](https://arxiv.org/abs/1502.00612) found strong evidence for dust. The combined data [could not establish a primordial gravitational-wave signal](https://www.esa.int/articles/about-us/directorates/science/planck/planck-gravitational-waves-remain-elusive).",
        model:
          "Undercut the inference. The measured excess still stands. The cosmic interpretation becomes `Unsupported`. To call it `Refuted` we would need a reason against it.",
      },
    ],
  },
];

export type Case = (typeof cases)[number] & {
  source: string;
  blocks: string[];
  output: string;
};

export function readCase(item: (typeof cases)[number], source: string, output: string): Case {
  // Break at the example's timeline comments, preserving all executable lines.
  const body = source.match(/fn main\(\) -> Result<\(\), Error> \{\n([\s\S]+)\n    Ok\(\(\)\)\n\}/)?.[1];
  const blocks = body?.replace(/^    /gm, "").split(/\n\n\/\/ [^\n]+\n/);
  if (!blocks || blocks.length !== item.steps.length || !output.trim())
    throw new Error(`Check the narrative and code blocks for ${item.slug}`);
  return { ...item, source, blocks, output: output.trimEnd() };
}
