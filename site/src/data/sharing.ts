export const films: Record<string, string> = {
  "/": "unless",
  "/examples/uber/": "uber",
  "/examples/orbit/": "orbit",
};

export const cardPath = (path: string) => `/og${path}image.png`;

export const summaries: Record<string, string> = {
  "why-unless":
    "Trace the evidence behind a decision and see what becomes possible when one missing requirement is met.",
  "getting-started":
    "Build your first evidence graph in Rust. Follow two experiments at CERN and see what changes when a second source confirms the first.",
  monitoring:
    "Follow a Netflix forecast through earnings day and see exactly when the original investment thesis needs another look.",
  evaluation:
    "Replay an old decision with the evidence you had at the time. Would Unless have told you anything you missed?",
  "designing-a-watch":
    "Two experiments reach the same conclusion. Should the second one trigger an alert? Choose which changes matter to your application.",
  integration:
    "Connect your application's decisions, source IDs and review process to the Unless Rust library.",
  mcp: "Run Unless over MCP with SQLite and OAuth. Ask an agent to explain decisions and preview the effects of withdrawing evidence.",
  "field-trials":
    "Follow a battery requirement through three research projects and see how a single observation changes both.",
  discovery:
    "Learn how to match new evidence to the requirements behind past decisions and choose which ones to revisit.",
  history: "Save a history of edits and recover the reasons behind a decision at any revision.",
  release:
    "Trace a shared test result through two features and a release decision in a runnable Rust example.",
  "technical-specs":
    "Explore how the Rust engine evaluates claims, handles conflicting evidence and propagates changes through the graph.",
  "claims-and-reasons":
    "Model facts, assumptions and competing arguments. Keep an observation separate from the conclusion it supports.",
  "what-if":
    "Find the evidence a decision depends on and preview the effect of removing several sources together.",
  watches:
    "Track changes to a conclusion or its supporting reasons and resume a watch from a saved revision.",
  errors: "Distinguish a missing reason from an invalid query and handle failed edits and retries.",
  model:
    "The reasoning model behind Unless, from alternative routes to support to conflicting evidence and historical replay.",
  origins:
    "Read the original research behind Unless, from truth maintenance to the problem of revisiting past decisions.",
};
