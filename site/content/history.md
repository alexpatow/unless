# Recover an earlier decision

A revision identifies a position in one workspace’s edit history. Keep the workspace ID and revision together in your research note so you can ask for the same explanation after the evidence changes.

## What did we know then?

> Show me the case for the particle at revision 2. Which observation was essential then? What supports it today?

On a fresh graph following [the CERN sequence](/examples/cern/), revision 2 includes ATLAS alone. `explain` and `critical_evidence` both accept a revision. The later CMS paper stays out of the historical answer.

A publication date and an edit revision answer different questions. If you add an old report today, yesterday’s explanation stays the same.

## What happened between reviews?

Use `impact` with the starting and ending revisions for a net comparison. Use `changes_since` for the individual events on one claim. A withdrawal followed by a restoration can produce two events and no net change.

## Can I cite this?

`search` returns a URL and an ID for a particular workspace, claim and revision. Give the ID to `fetch`. Pass the workspace, claim and revision in the result metadata to `explain`. A citation only works for someone with access to that workspace. Keep the original paper or filing alongside any reference to the saved reasoning.
