# Why Unless?

Unless is a Rust library that tracks why you made a decision. Change one piece of evidence and it shows you which conclusions still hold.

## What became possible?

On April 30, 2021, NASA announced a new job for its Mars helicopter. Ingenuity would help explore how aerial scouting could support a rover. There was still a flight to make.

What would you have watched that day? The announcement answered one question. The helicopter still had to reach its new airfield.

| Requirement | April 30 | May 7 |
| --- | --- | --- |
| A plan for the next mission | Announced | Announced |
| Relocation to the new airfield | Pending | Landed |
| Begin the next phase | Missing a reason | Supported |

In [our reconstruction of Ingenuity’s fifth flight](/examples/ingenuity/), a watch follows the proposed transition. When the landing report arrives, the watch tells you which decision is ready and which requirement just changed.

## What needs to be true?

Start with the decision. Write down what you’d have to believe to make it, then attach the observations behind each belief. Reuse a claim wherever it matters.

For Ingenuity, both requirements have to hold. Other decisions have several independent justifications. At CERN, [two experiments reported evidence for the same particle](/examples/cern/). In our model, either report supports the finding. The second report changes what the finding depends on, even though its standing stays the same.

## What no longer holds?

In 2014, the BICEP2 team reported a pattern in the sky. One possible explanation was primordial gravitational waves. How much of that interpretation depended on estimates of galactic dust?

The [BICEP2 reconstruction](/examples/bicep2/) separates the measurement from the inference. The later joint analysis challenges the inference. The measurement keeps its support. A reader following the interpretation has a reason to revisit it.

## Where it earns its keep

Look for decisions that outlive the conversation where you made them. The work pays off when one observation appears in several places, people can disagree about its implications, or the next relevant fact might arrive months later.

For a decision you can settle by looking up one value, a saved query may be enough. For a known date, set a reminder. The interesting case is when you recognize the new fact and have forgotten what depended on it.

[Try it on your own history](/docs/evaluation/) · [Plan an integration](/docs/integration/) · [Read the technical specs](/docs/technical-specs/)
