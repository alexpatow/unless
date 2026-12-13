# Reasoning model

What would change our minds? Can we subscribe to it?

A team expects build 27 to preserve the required fields in at least 98 of
100 files. They trust a vendor benchmark and their own staging trial.
A reviewer learns that the benchmark excluded nested tables, which are
common in the team's archive.

> **The benchmark no longer supports this prediction.** It excluded a
> format we rely on. The staging trial still supports the prediction.

The release manager wants that alert. The deployment gate only cares
whether the build can meet the target. Both subscribe to the same claim.

## What a reason means

A **claim** names a proposition with a scope. Fix the build, settings,
file set and comparison rules. A corrected report changes what we know
about build 27. Build 28 gets its own claim.

**Evidence** records an observation and its source version. A
**justification** explains why evidence and premises count for or against
a claim. Give each justification an identity. The vendor can be right
about its sample while the inference to this archive fails. Another team
can keep using the same benchmark.

The host collects observations, resolves identities, reviews objections
and decides what to do. Unless evaluates the accepted inputs. An objection
can defeat a particular inference without invalidating the evidence.
A question awaiting investigation has no effect on the result.

A **context** groups the assumptions and policy used for an evaluation.
The release team can exclude the benchmark for the archive while another
team accepts it for plain text. Both can inspect the same observation.

## How a claim stands

An argument needs all its premises. Under the default policy each must be
supported. A contested premise suspends the argument until the conflict
clears. Several arguments can stand independently. Reject a dependency
that would create a cycle.

| Reasons for | Reasons against | Standing |
| --- | --- | --- |
| Yes | No | Supported |
| No | Yes | Refuted |
| Yes | Yes | Contested |
| No | No | Unsupported |

Missing evidence gives no grounds against a claim. An evaluation error
must be reported separately.

### What would change the result?

- **Loss of support.** Withdraw the staging trial after the benchmark
  review. The prediction becomes unsupported. The build could still pass.
- **Counterexample.** Three distinct files fail. At most 97 can pass.
  Under the suite's counting rule, this bound defeats predictions based
  on samples. The claim is refuted. Ordinary opposing testimony alongside
  the trial would leave it contested.
- **Investigation.** Ask whether the vendor included nested tables.
  Preserve the question and what would answer it.

The host supplies the counting rule and the identity of each file.
Importing the report for B twice counts once. If C belongs to build 28,
correcting its report removes the bound against build 27. The staging
trial can support the prediction again. The old explanation still shows
which three files ruled it out.

Shared premises matter. If either of two studies supports a finding and
both rely on the same dataset, withdrawing the dataset alone can remove
all support. Test each withdrawal against the whole argument. Losing an
observation can also remove an objection and bring a different argument
back into play.

For each answer, show the assumption at stake, what evidence would
change it and whether a watch can detect that evidence. Finding no
counterexample says nothing about whether one exists.

## What a subscriber observes

Read the explanation at a revision and watch from that revision, exclusive.
A write between those calls must be visible. Follow the reasons upstream,
including dependencies the subscriber never named. Surface the net change
per affected claim and context at each revision.

For example, the host may learn months later that two papers used the
same dataset. A subscriber watching for independent replication should
hear about that discovery even if both papers still support the finding.

A change carries the previous explanation, the new explanation and the
cause. Losing one source for a premise changes the explanation even if
the premise and the conclusion both stay supported. A change behind an
inactive argument stays quiet unless it affects the explanation.
Compare grounds and standing independently. Replaying the same
interval yields the same changes in the same order. Retries, failed writes
and historical reads create no changes.

A preview answers a hypothetical question against a snapshot. It leaves
the live revision, other contexts and subscriber positions untouched.
A host can pin a decision to its claim, context, policy, revision and
effective time.

## When did we know?

A depot scanner records an arrival at 16:50 on Tuesday and syncs on
Wednesday. At Tuesday's 17:00 cutoff the scan was overdue. With
Wednesday's records the shipment arrived on time. Preserve both answers
by separating when an observation applies from when it entered the history.

A deadline describes what the host expected to observe. An overdue scan
alone says nothing about whether the truck arrived. Let the host supply
the clock so the alert and its resolution can be replayed.

## What belongs outside the engine?

The host decides who can see evidence and which changes deserve action.
Choose storage from the history a caller needs to recover after a restart.
Choose delivery from where consumers run and how far they can fall behind.
Neither choice changes how a reason bears on a claim.
