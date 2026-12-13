import { uber } from "./uber";
import { preview, claim, reason, observe, rule, decide, read, call, save } from "./calls";
const flight = decide(
  "orbit.test",
  "Propose a distributed computing flight test",
  "Both precedents are needed",
  ["orbit.compute", "orbit.link"],
);
export const cases = [
  uber,
  {
    slug: "orbit",
    question: "What would you still test if the launch forecast disappeared?",
    lesson: "Separate the evidence for a flight experiment from the cost of running an orbital data center.",
    year: "2017–25",
    topic: "Sensitivity",
    title: "Data centers in space?",
    summary: "What would still justify a flight test if you set the launch price forecast aside?",
    method: "what_if_withdraw",
    steps: [
      {
        title: "2017 · A server on the space station",
        text: "Hewlett Packard Enterprise sent a high-performance computer to the International Space Station. [NASA describes how it kept running](https://spinoff.nasa.gov/node/11565) for more than a year and a half. Putting a computer in orbit was already possible.",
        ask: "Keep this result. What did it establish?",
        answer:
          "A high-performance computer ran aboard the ISS. We still need a result for the link between computers.",
        calls: [
          save(
            ...observe(
              "orbit.compute",
              "A high-performance computer worked in orbit",
              "https://spinoff.nasa.gov/node/11565",
            ),
          ),
          read("orbit.compute"),
        ],
      },
      {
        title: "2025 · Can the computers talk to each other?",
        text: "In a lab, [Google’s Project Suncatcher](https://research.google/blog/exploring-a-space-based-scalable-ai-infrastructure-system-design/) demonstrated an optical link carrying 800 gigabits per second in each direction. The team proposed testing distributed computing on two satellites.",
        ask: "Do we have enough to propose a flight test?",
        answer:
          "Yes, if the space station result and the bench test are the two prerequisites. The flight is where we find out whether the link works between moving satellites.",
        calls: [
          save(
            ...observe(
              "orbit.link",
              "An optical link carried 800 Gbps in each direction on the bench",
              "https://research.google/blog/exploring-a-space-based-scalable-ai-infrastructure-system-design/",
            ),
          ),
          call("list_claims", {}),
          read("orbit.compute"),
          read("orbit.link"),
          preview(...flight),
        ],
      },
      {
        title: "The price of getting there",
        text: "Google modeled a scenario in which launch prices fall below $200 per kilogram by the mid-2030s. At that price, its estimate for launch and operations approaches the electricity bill of a comparable terrestrial facility per kilowatt-year. That comparison covers only part of the cost of a data center.",
        ask: "Use the price scenario for planning. Keep it separate from the test results.",
        answer:
          "The low-cost case now has two requirements. The flight test has a technical rationale, and we’ve accepted a forecast about the price of getting to orbit.",
        calls: [
          save(
            ...flight,
            ...observe(
              "orbit.cheap",
              "Assume launch prices fall below $200/kg by the mid-2030s",
              "https://research.google/blog/exploring-a-space-based-scalable-ai-infrastructure-system-design/",
            ),
            ...decide("orbit.cost", "Investigate the low-cost case", "Technical case plus launch price", [
              "orbit.test",
              "orbit.cheap",
            ]),
          ),
          read("orbit.cost"),
        ],
      },
      {
        title: "Set the forecast aside",
        text: "A colleague is happy to test the hardware but won’t rely on a price projection. Does that change the experiment?",
        ask: "Set the price forecast aside. Which proposal can we still defend?",
        answer:
          "Both prerequisites for the flight test still hold. The commercial case loses a premise. We haven’t assumed launch prices will stay flat. We’ve left that question open.",
        calls: [
          call("dependents", { claim: "orbit.cheap" }),
          call("what_if_withdraw", { claim: "orbit.cost", reasons: ["orbit.cheap.source"] }),
          read("orbit.test"),
        ],
      },
    ],
  },
  {
    slug: "ingenuity",
    question: "What becomes possible after one flight?",
    lesson: "Find the mission that was waiting on a landing report.",
    year: "2021",
    topic: "Discovery",
    title: "A second mission for Ingenuity",
    summary: "Flying on Mars was possible. What had to happen before the helicopter could start scouting?",
    method: "impact",
    steps: [
      {
        title: "A new job for the helicopter",
        text: "Ingenuity went to Mars to prove it could fly. By April, NASA saw a chance to find out how a helicopter could help a rover explore. [JPL described the change of plan](https://www.jpl.nasa.gov/news/nasas-ingenuity-helicopter-to-begin-new-demonstration-phase/).",
        ask: "What would have to happen before scouting could start?",
        answer:
          "In this reconstruction we need both a plan and a move to the next airfield. Keep those conditions separate so we can see which one is missing.",
        calls: [
          save(
            claim("mars.plan", "A plan for the next mission"),
            claim("mars.move", "Reach the new airfield"),
            ...decide("mars.scout", "Begin the new mission", "Plan and relocation", ["mars.plan", "mars.move"]),
          ),
          read("mars.scout"),
        ],
      },
      {
        title: "April 30 · The plan",
        text: "Perseverance was ahead of schedule, and its science team would be working nearby. [NASA announced the new phase](https://www.jpl.nasa.gov/news/nasas-ingenuity-helicopter-to-begin-new-demonstration-phase/) with two transition flights still to complete.",
        ask: "Record the plan. Are we ready?",
        answer: "The plan has support. The move still needs a flight report.",
        calls: [
          save(
            reason(
              "mars.announcement",
              "mars.plan",
              "https://www.jpl.nasa.gov/news/nasas-ingenuity-helicopter-to-begin-new-demonstration-phase/",
            ),
          ),
          read("mars.scout"),
        ],
      },
      {
        title: "May 7 · The landing",
        text: "On its fifth flight, Ingenuity flew 129 metres south and landed at another airfield for the first time. [JPL marked the flight as the transition to the new phase](https://www.jpl.nasa.gov/news/nasas-ingenuity-mars-helicopter-completes-first-one-way-trip/).",
        ask: "Add the landing. Which decision changed?",
        answer: "The relocation and the scouting decision both gained support. The April plan is unchanged.",
        calls: [
          save(
            reason(
              "mars.landing",
              "mars.move",
              "https://www.jpl.nasa.gov/news/nasas-ingenuity-mars-helicopter-completes-first-one-way-trip/",
            ),
          ),
          call("impact", { before: 5, revision: 6 }),
        ],
      },
    ],
  },
  {
    slug: "cern",
    question: "What does a second source buy us?",
    lesson: "Find out when a finding stops depending on one detector.",
    year: "2012",
    topic: "Corroboration",
    title: "Two experiments, one new particle",
    summary: "What changes when a second experiment at CERN supports the same finding?",
    method: "critical_evidence",
    steps: [
      {
        title: "July 4 · A shared finding",
        text: "At [a seminar at CERN](https://home.cern/cern-experiments-observe-particle-consistent-with-long-sought-higgs-boson/), two teams presented evidence for a new particle around 125–126 GeV. Establishing its precise properties would take further work.",
        ask: "What exactly should we record?",
        answer:
          "Keep the claim narrow. The two teams observed a new particle in this mass range. We’ll consider its identity separately.",
        calls: [save(claim("particle", "A new particle near 125–126 GeV"))],
      },
      {
        title: "The ATLAS result",
        text: "The [ATLAS paper](https://arxiv.org/abs/1207.7214) reports a neutral boson with a measured mass of 126.0 GeV, with uncertainties from the data and the measurement process.",
        ask: "Add ATLAS. What’s essential?",
        answer:
          "ATLAS is the sole reason so far. If we set that paper aside, there’s nothing left supporting the finding.",
        calls: [
          save(reason("atlas", "particle", "https://arxiv.org/abs/1207.7214")),
          call("critical_evidence", { claim: "particle" }),
        ],
      },
      {
        title: "The CMS result",
        text: "In a separate detector, [the CMS team](https://arxiv.org/abs/1207.7235) also saw a new particle. Its mass estimate was 125.3 GeV.",
        ask: "Count CMS independently. What changed?",
        answer:
          "We still have a finding. Now either paper can support it alone. Setting aside ATLAS would make CMS essential.",
        calls: [
          save(reason("cms", "particle", "https://arxiv.org/abs/1207.7235")),
          call("changes_since", { claim: "particle", after: 2 }),
          call("critical_evidence", { claim: "particle" }),
          call("what_if_withdraw", { claim: "particle", reasons: ["atlas"] }),
        ],
      },
    ],
  },
  {
    slug: "netflix",
    question: "What did we believe in January?",
    lesson: "Read the original forecast after the quarter closes and trace the change back to the filing.",
    year: "2022",
    topic: "Monitoring",
    title: "The quarter Netflix missed its forecast",
    summary:
      "How do you update a growth assumption while keeping the reasoning behind the original forecast?",
    method: "changes_since",
    steps: [
      {
        title: "January 20 · The forecast",
        text: "Netflix [forecast a net gain of 2.5 million paid memberships](https://www.sec.gov/Archives/edgar/data/1065280/000106528022000035/ex991_q421.htm) for the first quarter of 2022.",
        ask: "Use management’s forecast as our working assumption.",
        answer:
          "The forecast supports a gain of at least 2.5 million. Save this revision for the earnings review.",
        calls: [
          save(
            claim("netflix.q1", "Q1 2022 net paid additions reach 2.5 million"),
            reason(
              "netflix.guidance",
              "netflix.q1",
              "https://www.sec.gov/Archives/edgar/data/1065280/000106528022000035/ex991_q421.htm",
            ),
          ),
          read("netflix.q1"),
        ],
      },
      {
        title: "April 19 · The result",
        text: "Netflix [reported a net loss of 200,000 paid memberships](https://www.sec.gov/Archives/edgar/data/1065280/000106528022000144/ex991_q122.htm). Even excluding the impact of suspending service in Russia, the net gain would have been 500,000.",
        ask: "Keep the forecast and add the reported result. Do they agree?",
        answer: "The result falls short. While both reasons count, the claim is contested.",
        calls: [
          save(
            reason(
              "netflix.actual",
              "netflix.q1",
              "https://www.sec.gov/Archives/edgar/data/1065280/000106528022000144/ex991_q122.htm",
              "against",
            ),
          ),
          read("netflix.q1"),
        ],
      },
      {
        title: "Which number counts?",
        text: "An analyst can still trace a January decision back to the guidance available at the time. The same guidance has a different role once the quarter is over.",
        ask: "Use the actuals to settle the quarter. Can I still read January’s case?",
        answer:
          "Yes. The reported loss now refutes the claim. At revision 2 the forecast was our only reason, and you can still inspect it.",
        calls: [
          save({
            op: "undercut",
            reason: "netflix.guidance",
            source: "https://www.sec.gov/Archives/edgar/data/1065280/000106528022000144/ex991_q122.htm",
            rationale: "The quarterly result supersedes guidance for this period",
          }),
          read("netflix.q1"),
          call("changes_since", { claim: "netflix.q1", after: 2 }),
          call("explain", { claim: "netflix.q1", revision: 2 }),
        ],
      },
    ],
  },
  {
    slug: "bicep2",
    question: "Can we keep the observation?",
    lesson: "Challenge the interpretation and check what survives.",
    year: "2014–15",
    topic: "Reassessment",
    title: "What BICEP2 saw in the sky",
    summary: "When galactic dust could explain the signal, which part of the original finding still held?",
    method: "explain",
    steps: [
      {
        title: "2014 · A pattern in the sky",
        text: "The [BICEP2 team measured excess B-mode polarization](https://arxiv.org/abs/1403.3985). One possible origin was gravitational waves from the early universe. The published paper also left room for dust to explain the entire excess.",
        ask: "Keep the observation separate from our interpretation.",
        answer:
          "The signal has its own source. A second reason connects the signal to the proposed origin under the early dust estimates.",
        calls: [
          save(
            ...observe(
              "sky.signal",
              "The team measured excess B-mode polarization",
              "https://arxiv.org/abs/1403.3985",
            ),
            ...rule(
              "sky.origin",
              "Primordial gravitational waves explain the excess",
              "Provisional interpretation under early dust estimates",
              ["sky.signal"],
            ),
          ),
          read("sky.origin"),
        ],
      },
      {
        title: "How much depends on dust?",
        text: "What would be left if a reviewer stopped relying on those estimates? This is a question we can ask of the model before reading the later result.",
        ask: "Preview setting aside that interpretation.",
        answer: "The proposed origin loses support. The detector measurement still stands.",
        calls: [
          call("what_if_withdraw", { claim: "sky.origin", reasons: ["sky.origin.rule"] }),
          read("sky.signal"),
        ],
      },
      {
        title: "2015 · A wider view",
        text: "The [joint analysis with Keck and Planck](https://arxiv.org/abs/1502.00612) found strong evidence for dust. The combined data [could not establish a primordial gravitational-wave signal](https://www.esa.int/articles/about-us/directorates/science/planck/planck-gravitational-waves-remain-elusive).",
        ask: "Accept the objection to the inference. What do we still know?",
        answer:
          "We’ve kept the signal and the record of why we once interpreted it this way. The origin is unresolved. The joint analysis leaves us without a reason to assert it.",
        calls: [
          save({
            op: "undercut",
            reason: "sky.origin.rule",
            source: "https://arxiv.org/abs/1502.00612",
            rationale: "Dust can account for the signal",
          }),
          read("sky.origin"),
          read("sky.signal"),
        ],
      },
    ],
  },
];
