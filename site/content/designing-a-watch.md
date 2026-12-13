# Designing a watch

On July 4, 2012, ATLAS and CMS presented evidence for a new particle near 125–126 GeV. In [the CERN reconstruction](/examples/cern/), we enter those results one at a time. Should the second observation trigger an alert?

## Start with the decision

A reader tracking whether anyone has observed the particle needs one alert. A reader waiting for independent corroboration needs to know when the second experiment reports a result.

Give the claim a precise scope. Observing a particle in that mass range and determining all its properties are different questions. Our example watches the observation.

## Ask what would change your mind

| Question | What to inspect |
| --- | --- |
| Does the finding have support? | Read its standing with `explain`. |
| Does it depend on one particular report? | Ask `critical_evidence` which individual sources would change the standing if withdrawn. |
| What if you set aside both results? | Use `what_if_withdraw` with both reasons. The live watch stays quiet. |

Before treating a second report as independent, check which experiment collected the data. A second citation to the same observation adds no independent evidence. The application owns that judgment.

## Decide when to interrupt

**After ATLAS.** The claim gains support. The ATLAS observation is critical because it is the only one in the graph.

**After CMS.** The claim still has support. Either observation now suffices under the rule we chose. Neither is individually critical.

If corroboration itself is a requirement, give each experiment its own claim and require both with `support_if`. Then the second observation changes the standing of that combined claim. [Ingenuity’s transition](/examples/ingenuity/) uses this pattern for two different requirements.

## Choose a delivery rule

| Reader | Deliver |
| --- | --- |
| Reader following the finding | Changes in standing |
| Researcher maintaining a bibliography | Changes in the active grounds |
| Reviewer waiting for corroboration | Support for the claim that both experiments observed the particle |

A watch skips edits that leave the active explanation unchanged. If every source edit matters, also read the application’s edit log.

[Implement a watch in Rust](/docs/watches/) · [Preview a withdrawal](/docs/what-if/)
