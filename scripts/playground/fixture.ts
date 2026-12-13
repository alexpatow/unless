import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { connect } from "../mcp-client";
import { reports2010 } from "../../site/src/data/uber";
import { claim, decision, reason, type Edit } from "../../site/src/data/calls";

// These are synthetic local identities. No provider, token or hosted URL is used.
const members = ["Ada", "Ravi", "Lea"].map((name, i) => ({ name, id: "github:000" + (i + 1) }));
const editors = members.slice(0, 2).map((m) => m.id);
const roster = {
  members,
  workspaces: [
    { id: "firm", name: "Investment committee", kind: "institution", editors, readers: [members[2].id] },
    { id: "mobility", name: "Mobility research", kind: "team", editors },
  ],
};
type Client = Awaited<ReturnType<typeof connect>>;

const question = "Invest in UberCab";
const notes = [
  "Ask for four Friday nights of repeat bookings at full fare.",
  "Check how much drivers make from airport trips instead.",
  "Compare the contracts with other private car services.",
];

// Reuse the two operating reports from the public 2010 reconstruction.
// Only the analyst interpretations and their private notes are fictional.
async function seed(clients: Client[]) {
  const [ada, ravi] = clients;
  const save = (client: Client, workspace: string, expected_revision: number, edits: Edit[]) =>
    client.call("apply_edits", { workspace, expected_revision, edits, request_id: crypto.randomUUID() });
  await save(ada, "mobility", 0, reports2010.july);
  const sept = await save(ravi, "firm", 0, reports2010.september);
  const oct = await save(ada, "firm", sept.revision, reports2010.october);
  const invest = await save(ada, "firm", oct.revision, [
    decision("ada.invest", question),
    {
      ...reason("ada.demand", "ada.invest", "A record week with unmet demand makes me want to invest."),
      premises: ["uber.week"],
    },
  ]);
  const result = await save(ravi, "firm", invest.revision, [
    decision("ravi.invest", question),
    {
      ...reason(
        "ravi.capacity",
        "ravi.invest",
        "Customers saw no cars during a record week. I’d wait until pickup is reliable.",
        "against",
      ),
      premises: ["uber.week"],
    },
    {
      ...reason(
        "ravi.nights",
        "ravi.invest",
        "September’s trouble covering peak nights is enough for me to wait.",
        "against",
      ),
      premises: ["uber.busy"],
    },
  ]);
  for (const [i, client] of clients.entries()) {
    await save(client, "personal", 0, [claim("uber.note", "UberCab · " + notes[i])]);
  }
  return result.revision;
}

export async function createFixture() {
  const root = mkdtempSync(join(tmpdir(), "unless-playground-"));
  const db = join(root, "trial.sqlite3");
  const access = join(root, "trial.access.json");
  const clients: Client[] = [];
  async function close(interrupted = false) {
    const exits = await Promise.allSettled(clients.map((client) => client.close(interrupted)));
    rmSync(root, { recursive: true, force: true });
    const failure = exits.find((exit) => exit.status === "rejected");
    if (failure) throw failure.reason;
  }
  try {
    writeFileSync(access, JSON.stringify(roster), { mode: 0o600 });
    for (const member of members) clients.push(await connect({ db, access, member: member.id }));
    const revision = await seed(clients);
    return { members, clients, revision, close };
  } catch (error) {
    await close();
    throw error;
  }
}
