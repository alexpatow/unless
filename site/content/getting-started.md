# Getting started

Two experiments at CERN reported a new particle on July 4, 2012. If you already knew about ATLAS, what did you learn from CMS?

## Run the CERN example

From the repository root, install the pinned tools and run the program.

```sh
mise install
cargo run --quiet --example cern
```

```text
Supported  Sources: 1
Supported  Sources: 2
```

The same finding appears twice. To see what changed, follow the three parts of `crates/unless/examples/cern.rs`. We enter the two results one at a time so we can inspect each step.

## Watch one claim

Start with the finding both experiments reported. Save the claim handle and open a watch at the engine’s current revision. The watch will report changes from here on.

{{excerpt:cern:0}}

## Record ATLAS

In this reconstruction, either experiment can support the finding independently. Enter ATLAS first and ask the watch what changed.

{{excerpt:cern:1}}

The finding moved from `Unsupported` to `Supported`. ATLAS is critical because setting it aside would leave the claim without support.

## Record CMS

Give CMS its own reason for the same claim. Before reading the assertions, decide whether you’d send another alert.

{{excerpt:cern:2}}

[`grounds_changed()`](/api/unless/struct.Change.html#method.grounds_changed) is true because the explanation now includes CMS. [`standing_changed()`](/api/unless/struct.Change.html#method.standing_changed) is false because the finding already had support. A memo should cite both papers. An alert about a newly supported finding should fire only once.

## Set one result aside

Try adding these lines just before `Ok(())` in the same file, then rerun the command.

```rs
engine.withdraw(atlas)?;
let change = engine.poll(&mut watch).unwrap();
assert!(!change.standing_changed());
assert_eq!(engine.critical_evidence(particle)?.len(), 1);
```

This is a hypothetical withdrawal. CMS alone now carries the finding. The decision holds, but the next withdrawal would change it.

Read the [original sources and full program](/examples/cern/), [design a watch](/docs/designing-a-watch/) or [add Unless to your application](/docs/integration/).
