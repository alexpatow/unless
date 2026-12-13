const $ = (id) => document.getElementById(id);
const workspace = "firm";
const sourceKeys = ["uber.week", "uber.busy"];
const decisionKeys = ["ada.invest", "ravi.invest"];
const fixture = await fetch("/fixture").then((r) => r.json());
const params = new URLSearchParams(location.search);
const channel = new BroadcastChannel("unless-playground");
channel.onmessage = () => {
  // Show that a preview is stale. Never silently rebase a user's pending write.
  if (draft) {
    $("changed").textContent =
      "The committee changed in another tab. Cancel this preview to load the latest evidence.";
    $("changed").hidden = false;
    $("save")?.setAttribute("disabled", "");
    return;
  }
  refresh().catch(report);
};
let member = Math.max(
  0,
  fixture.members.findIndex((m) => m.name === params.get("as")),
);
let space,
  evidence,
  decisions,
  draft,
  epoch = 0,
  searchId = 0;

function element(tag, text, cls) {
  const item = document.createElement(tag);
  if (text !== undefined) item.textContent = text;
  if (cls) item.className = cls;
  return item;
}

function report(error) {
  if (error?.name === "AbortError") return;
  $("error").hidden = !error;
  $("error").textContent = error?.message ?? "";
}

function button(label, fn, cls) {
  const el = element("button", label, cls);
  el.type = "button";
  el.onclick = async () => {
    el.disabled = true;
    report();
    try {
      await fn();
    } catch (err) {
      report(err);
    } finally {
      el.disabled = false;
    }
  };
  return el;
}

async function call(name, args = {}) {
  const current = epoch;
  const response = await fetch("/call", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ member, name, args }),
  });
  const reply = await response.json();
  if (current !== epoch) throw new DOMException("Member changed", "AbortError");
  if (reply.error) {
    let message = reply.error;
    try {
      message = JSON.parse(reply.error).error ?? reply.error;
    } catch {}
    throw new Error(message);
  }
  return reply.result;
}

function choice(status) {
  return { Supported: "Invest", Refuted: "Wait", Unsupported: "Open", Contested: "Contested" }[status];
}
function projected(view) {
  return draft?.changed.find((d) => d.claim === view.key)?.to ?? view.standing;
}
function reportReason(index) {
  return evidence[index].reasons.find((r) => r.key === sourceKeys[index] + ".source");
}
function sourceActive(index) {
  const enabled = reportReason(index).enabled;
  return draft?.index === index ? !enabled : enabled;
}

function activeReason(reason) {
  return (
    reason.enabled &&
    reason.premises.every((key) => {
      const source = evidence.find((item) => item.key === key);
      if (source) return projected(source) === "Supported";
      const changed = draft?.changed.find((change) => change.claim === key);
      return changed ? changed.to === "Supported" : !reason.blocked_by.includes(key);
    })
  );
}

function draw() {
  const svg = $("links");
  svg.replaceChildren();
  function add(tag, attrs) {
    const node = document.createElementNS("http://www.w3.org/2000/svg", tag);
    for (const [name, value] of Object.entries(attrs)) node.setAttribute(name, value);
    svg.append(node);
  }
  const y = (i) => 76 + 152 * i;
  for (const [j, decision] of decisions.entries()) {
    for (const reason of decision.reasons) {
      const i = sourceKeys.indexOf(reason.premises[0]);
      if (i === -1) continue;
      const active = activeReason(reason);
      const cls = draft?.index === i ? "pending" : active ? "" : "inactive";
      const n = active ? 10 : 0;
      for (let k = -n; k <= n; k++) {
        add("path", { class: cls, d: `M18 ${y(i)} C100 ${y(i) + k * 2} 120 ${y(j) + k * 2} 202 ${y(j)}` });
      }
    }
  }
  for (const i of [0, 1]) {
    add("circle", { cx: 18, cy: y(i), r: 8, fill: sourceActive(i) ? "#191919" : "#c7c7c6" });
    add("circle", {
      cx: 202,
      cy: y(i),
      r: 9,
      fill: projected(decisions[i]) === "Unsupported" ? "#c7c7c6" : "#ed4b16",
    });
  }
}

function render() {
  const writer = space.role === "editor";
  $("access").textContent = `${fixture.members[member].name} · ${space.role} · revision ${space.revision}`;
  $("evidence").replaceChildren(
    ...evidence.map((view, i) => {
      const source = reportReason(i);
      const section = element("div", undefined, "entry");
      const link = element("a", i ? "September report ↗" : "October report ↗");
      link.href = source.source;
      link.target = "_blank";
      link.rel = "noopener noreferrer";
      const row = element("div", undefined, "row");
      row.append(
        link,
        element("span", source.author.name + " · " + (sourceActive(i) ? "active" : "withdrawn"), "mono"),
      );
      section.append(row, element("p", view.text + "."));
      const own = writer && source.author.id === fixture.members[member].id;
      if (own) {
        const label = source.enabled ? "Preview withdrawal →" : "Preview restoration →";
        if (draft?.index === i) section.append(element("span", "Preview only", "mono active"));
        else section.append(button(label, () => preview(i), "action"));
      } else {
        section.append(
          element(
            "span",
            writer ? "Only " + source.author.name + " can edit this source." : "Read-only access",
            "muted",
          ),
        );
      }
      return section;
    }),
  );
  $("decisions").replaceChildren(
    ...decisions.map((view) => {
      const section = element("div", undefined, "entry");
      const row = element("div", undefined, "row");
      const status = projected(view);
      row.append(element("strong", view.author.name), element("strong", choice(status), "active"));
      const grounds = view.reasons.filter(activeReason);
      const text = grounds[0]?.source ?? "No active reason remains for this decision.";
      section.append(
        row,
        element("p", text),
        element(
          "span",
          `${grounds.length} active ${grounds.length === 1 ? "reason" : "reasons"} · ${status}`,
          "mono",
        ),
      );
      return section;
    }),
  );
  draw();
  const actions = $("actions");
  actions.replaceChildren();
  if (draft) {
    const changes = draft.affected_decisions.map(
      (d) =>
        d.owner.name + " · " + (d.from === d.to ? "reasons changed" : choice(d.from) + " → " + choice(d.to)),
    );
    actions.append(
      element("span", "Preview", "mono"),
      element("p", changes.join("    /    ")),
      button("Cancel", cancel),
      button(draft.edits[0].op === "withdraw" ? "Save withdrawal" : "Save restoration", commit, "black"),
    );
    actions.lastChild.id = "save";
  } else {
    actions.append(
      element(
        "p",
        writer
          ? "Switch members to compare access and review what changed."
          : "Lea can read the committee’s work. Switch to Ada to test the October report.",
      ),
      button("Refresh ↻", refresh, "action"),
    );
  }
}

async function preview(index) {
  const source = reportReason(index);
  const edits = [{ op: source.enabled ? "withdraw" : "restore", reason: source.key }];
  const result = await call("preview_edits", { workspace, edits, expected_revision: space.revision });
  draft = { ...result, edits, index, request_id: crypto.randomUUID() };
  render();
  if (matchMedia("(max-width:740px)").matches) $("actions").scrollIntoView({ block: "center" });
}

function cancel() {
  if (!$("changed").hidden) return refresh();
  draft = null;
  render();
}

async function commit() {
  const { edits, before, request_id } = draft;
  await call("apply_edits", { workspace, edits, expected_revision: before, request_id });
  channel.postMessage("updated");
  await refresh();
}

async function refresh() {
  const current = ++epoch;
  report();
  $("changed").hidden = true;
  draft = null;
  $("board").setAttribute("aria-busy", "true");
  $("actions").replaceChildren();
  $("matches").replaceChildren();
  $("updates").hidden = true;
  const { workspaces, member: actor } = await call("list_workspaces");
  space = workspaces.find((s) => s.id === workspace);
  const explain = (claim) => call("explain", { workspace, claim, revision: space.revision, audit: true });
  const data = await Promise.all([...sourceKeys, ...decisionKeys].map(explain));
  const review = await call("review_decisions", {
    workspace,
    since: fixture.revision,
    through: space.revision,
    mine: true,
  });
  if (epoch !== current) return;
  evidence = data.slice(0, 2);
  decisions = data.slice(2);
  render();
  $("updates").hidden = !review.decisions.length;
  $("updates").replaceChildren(element("h3", "Your review since revision " + fixture.revision));
  for (const d of review.decisions) {
    const event = d.first_change;
    if (!event) {
      $("updates").append(element("p", `New decision · ${d.text} · ${d.standing}`));
      continue;
    }
    const source =
      { "uber.week.source": "the October report", "uber.busy.source": "the September report" }[
        event.reason
      ] ?? event.reason;
    const action = { withdraw: "withdrew", restore: "restored", reason: "added", undercut: "undercut" }[
      event.cause
    ];
    const effect =
      event.from === event.to
        ? `Your reasons changed. Your decision held at “${choice(event.to)}”.`
        : `Your decision moved from “${choice(event.from)}” to “${choice(event.to)}”.`;
    const now = d.standing === event.to ? "" : ` It’s now “${choice(d.standing)}”.`;
    $("updates").append(
      element("p", `${event.author.name} ${action} ${source} at revision ${event.revision}. ${effect}${now}`),
    );
  }
  $("who").textContent = actor.name;
  $("scope").textContent = workspaces.map((s) => s.name).join(" · ");
  $("board").setAttribute("aria-busy", "false");
  await find();
}

async function find() {
  const request = ++searchId;
  const query = $("query").value.trim();
  if (!query) {
    $("matches").replaceChildren();
    return;
  }
  const { results } = await call("search", { query });
  if (searchId !== request) return;
  $("matches").replaceChildren(
    ...results.map((hit) => {
      const detail = element("details");
      const { workspace, revision, author } = hit.metadata;
      const summary = element("summary", hit.title);
      summary.append(element("span", `${workspace} · ${author.name} · r${revision}`, "mono"));
      detail.append(summary);
      detail.ontoggle = async () => {
        if (!detail.open || detail.querySelector("pre")) return;
        try {
          const result = await call("fetch", { id: hit.id });
          detail.append(element("pre", JSON.stringify(JSON.parse(result.text), null, 2)));
        } catch (error) {
          detail.append(element("pre", error.message));
        }
      };
      return detail;
    }),
  );
  if (!results.length) $("matches").append(element("p", "No matching claims in your workspaces."));
}

function example() {
  const claim = "uber.week";
  const examples = {
    list_workspaces: {},
    review_decisions: { workspace, since: fixture.revision, mine: true },
    search: { query: "Uber" },
    fetch: { id: "Paste an ID from search" },
    list_claims: { workspace },
    explain: { workspace, claim, audit: true },
    changes_since: { workspace, claim: "ada.invest", from_creation: true },
    impact: { workspace, before: fixture.revision, revision: space?.revision ?? fixture.revision },
    what_if_withdraw: { workspace, claim: "ravi.invest", reasons: ["uber.week.source"] },
    draft_conditions: {
      workspace,
      decision: { key: "my.followup", text: "Schedule a follow-up" },
      conditions: [{ key: claim, text: evidence?.[0]?.text }],
      rule_key: "my.reason",
      rationale: "Check unmet demand",
      mode: "all",
    },
  };
  const proposal = {
    workspace: "personal",
    edits: [{ op: "claim", key: "uber.followup", text: "UberCab · Check how often riders return." }],
  };
  const name = $("tool").value;
  $("args").value = JSON.stringify(
    examples[name] ?? (name.endsWith("_edits") ? proposal : { workspace, claim }),
    null,
    2,
  );
  $("result").textContent = "";
}

async function select(index) {
  member = index;
  history.replaceState(null, "", "?as=" + fixture.members[member].name);
  $("members").replaceChildren(
    ...fixture.members.map(({ name }, i) => {
      const el = button(name, () => select(i));
      el.setAttribute("aria-pressed", String(member === i));
      return el;
    }),
  );
  $("updates").replaceChildren();
  $("result").textContent = $("args").value = $("scope").textContent = $("who").textContent = "";
  $("query").value = "Uber";
  await refresh();
  example();
}
$("tool").replaceChildren(...fixture.tools.map(({ name }) => element("option", name)));
$("tool").value = "review_decisions";
$("tool").onchange = example;
$("find").onsubmit = (e) => {
  e.preventDefault();
  find().catch(report);
};
$("run").onsubmit = async (e) => {
  e.preventDefault();
  const name = $("tool").value;
  const current = epoch;
  try {
    const response = await call(name, JSON.parse($("args").value));
    $("result").textContent = JSON.stringify(response, null, 2);
    if (name === "apply_edits") {
      if (response.workspace === workspace && response.revision !== response.before)
        channel.postMessage("updated");
      await refresh();
    }
  } catch (error) {
    if (current === epoch) $("result").textContent = error.message;
  }
};
await select(member).catch(report);
