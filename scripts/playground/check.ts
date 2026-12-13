import assert from "node:assert/strict";
import { createFixture } from "./fixture";

const fixture = await createFixture();
try {
  const {
    clients: [ada, ravi, lea],
    revision,
  } = fixture;
  const workspace = "firm";
  const decisions = async (client = ada) =>
    (await client.call("review_decisions", { workspace })).decisions.map(
      (d: { standing: string }) => d.standing,
    );
  assert.deepEqual(await decisions(lea), ["Supported", "Refuted"]);
  const hits = await ada.call("search", { query: "UberCab" });
  const inSpace = (id: string) =>
    hits.results.find((r: { metadata: { workspace: string } }) => r.metadata.workspace === id);
  const personal = inSpace("personal");
  const team = inSpace("mobility");
  assert.match((await ravi.call("fetch", { id: team.id })).title, /taxi fare/);
  await assert.rejects(lea.call("fetch", { id: team.id }), /unknown_citation/);
  await assert.rejects(ravi.call("fetch", { id: personal.id }), /unknown_citation/);
  const proposal = {
    workspace,
    expected_revision: revision,
    edits: [{ op: "withdraw", reason: "uber.week.source" }],
  };
  const preview = await ada.call("preview_edits", proposal);
  assert.deepEqual(await decisions(ravi), ["Supported", "Refuted"]);
  await assert.rejects(lea.call("apply_edits", proposal), /read_only/);
  await assert.rejects(ravi.call("apply_edits", proposal), /not_author/);
  const receipt = await ada.call("apply_edits", proposal);
  assert.deepEqual(receipt.affected_decisions, preview.affected_decisions);
  assert.deepEqual(receipt.grounds_only, ["ravi.invest"]);
  assert.deepEqual(await decisions(lea), ["Unsupported", "Refuted"]);
  const review = await ravi.call("review_decisions", { workspace, since: revision, mine: true });
  assert.equal(review.decisions[0].first_change.author.name, "Ada");
  assert.equal(review.decisions[0].first_change.cause, "withdraw");
  assert.deepEqual(review.decisions[0].first_change.example_path, ["uber.week", "ravi.invest"]);
  const stale = { ...proposal, edits: [{ op: "withdraw", reason: "uber.busy.source" }] };
  await assert.rejects(ravi.call("apply_edits", stale), /revision_conflict/);
  await ada.call("apply_edits", {
    workspace,
    expected_revision: receipt.revision,
    edits: [{ op: "restore", reason: "uber.week.source" }],
  });
  assert.deepEqual(await decisions(ravi), ["Supported", "Refuted"]);
  console.log(
    "Verified private notes, shared evidence, conflicting decisions, review, recovery and permissions across three MCP clients.",
  );
} finally {
  await fixture.close();
}
