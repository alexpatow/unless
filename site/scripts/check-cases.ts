import assert from "node:assert/strict";
import { cases } from "../src/data/cases";
import { connect } from "../../scripts/mcp-client";

// Replay the published parameters through the real stdio server with a fresh graph for each story.
for (const { slug, steps, method } of cases) {
  const calls = steps.flatMap((step) => step.calls);
  assert(
    calls.some((c) => c.name === method),
    slug + " missing " + method,
  );
  const client = await connect();
  const results = [];
  try {
    for (const request of calls) results.push(await client.call(request.name, request.arguments));
  } finally {
    await client.close();
  }
  const last = results.at(-1);
  if (slug === "uber" || slug === "orbit") {
    const loss = results[calls.findIndex((c) => c.name === "what_if_withdraw")];
    assert.equal(loss.to, "Unsupported");
    assert.equal(last.standing, "Supported");
    const archive = results[calls.findIndex((c) => c.name === "list_claims")];
    const records = archive.claims.map((c: { key: string }) => c.key);
    if (slug === "uber") {
      const pickup = archive.claims.find((c: { key: string }) => c.key === "uber.pickup");
      assert.match(pickup.text, /6\.6 minutes.*2012.*3\.8 minutes.*2014/);
      assert(!records.includes("uber.density"));
      assert(!records.includes("uber.bookings"));
      assert.equal(last.key, "uber.premium");
      assert.equal(last.kind, "claim");
    } else {
      assert.deepEqual(records, ["orbit.compute", "orbit.link"]);
      assert.equal(last.key, "orbit.test");
      assert.equal(last.kind, "decision");
    }
  } else if (slug === "ingenuity") {
    assert.deepEqual(
      last.affected_decisions.map((d: { claim: string }) => d.claim),
      ["mars.scout"],
    );
    assert.deepEqual(
      last.changed.map((c: { claim: string }) => c.claim),
      ["mars.move", "mars.scout"],
    );
  } else if (slug === "cern") {
    assert.equal(last.to, "Supported");
    assert.equal(last.grounds_changed, true);
  } else if (slug === "netflix") {
    assert.equal(last.revision, 2);
    assert.equal(last.standing, "Supported");
  } else if (slug === "bicep2") {
    assert.equal(last.key, "sky.signal");
    assert.equal(last.standing, "Supported");
  }
  console.log(slug, calls.length, "MCP calls verified");
}
