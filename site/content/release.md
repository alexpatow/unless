# Release example

A team is about to ship build 27. Two features need to work. One test report supports both. Watch what happens to the case for shipping when that report turns out to describe a different build.

## Record the reasoning

Start with two observations. The automated test suite passed and a tester placed a real order. The first observation bears on both search and checkout. The second only tells us about checkout.

Use one claim for the shared test result. Two calls to `support_if` give checkout two independent reasons. The release has one argument that requires both features.

## Read the graph

Each snapshot lists the premises behind each active argument. Follow the test report forward to see what a correction could affect. Follow the release backward to see why it stands.

When the log identifies the wrong build, the team accepts an objection to the use of that report. The old run really did pass. It tells us nothing about build 27.

Search loses its only reason. Checkout keeps the manual order. The release requires both, so it loses support as well. If the team gets a passing run for the right build, the same arguments count again.

## Run it in Rust

Run `cargo run --example release` from the repository root. Each group of lines is a snapshot. The last columns show the evidence or premises that still count.

{{example:release}}

## Where the application comes in

The application checked which build ran. It also chose the rule that both features need support before shipping. Unless follows the links, computes the consequences and makes the old explanations available.

Another team could use the same test history and choose a different rule. For example, a feature flag might let them ship checkout while holding back search.
