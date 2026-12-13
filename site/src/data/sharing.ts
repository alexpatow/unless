export const films: Record<string, string> = {
  "/": "unless",
  "/examples/uber/": "uber",
  "/examples/orbit/": "orbit",
};

export const cardPath = (path: string) => `/og${path}image.png`;

export const summaries: Record<string, string> = {
  "why-unless":
    "Trace the evidence behind a decision and see what becomes possible when one missing requirement is met.",
  "getting-started": "Connect an MCP client and ask what a second observation at CERN adds to the first.",
  monitoring: "Return to an investment thesis after an earnings report. Which assumptions still hold?",
  evaluation: "Replay a decision using only the evidence available at the time.",
  workspaces: "Share evidence, keep separate judgments and see whose decisions a new report affects.",
  integration: "Host Unless with SQLite and OAuth. Choose who can read and edit each workspace.",
  mcp: "Explore the MCP tools for tracing evidence, testing assumptions and reviewing proposed changes.",
  discovery:
    "Extract figures from a report with your assistant and discover connections across earlier observations.",
  history: "Recover the evidence behind a decision at an earlier revision.",
  "technical-specs": "How Unless evaluates claims, handles conflicting evidence and propagates changes.",
  "claims-and-reasons": "Keep an observation separate from the conclusion it supports.",
  "what-if": "Preview what would happen if you withdrew several sources together.",
  watches: "Review changes to a conclusion and its supporting reasons since your last visit.",
  errors: "Recover from invalid edits, missing keys and stale revisions.",
  origins: "Read the original research behind Unless, from truth maintenance to revisiting decisions.",
};
