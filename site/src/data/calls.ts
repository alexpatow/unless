export type Edit = { op: string; [key: string]: unknown };
export const call = (name: string, args: Record<string, unknown>) => ({ name, arguments: args });
export const claim = (key: string, text: string): Edit => ({ op: "claim", key, text });
export const decision = (key: string, text: string): Edit => ({ op: "decision", key, text });
export const reason = (key: string, claim: string, source: string, side = "for"): Edit => ({
  op: "reason",
  key,
  claim,
  side,
  source,
});
export const observe = (key: string, text: string, source: string) => [
  claim(key, text),
  reason(key + ".source", key, source),
];
const withRule =
  (register: typeof claim) => (key: string, text: string, source: string, premises: string[]) => [
    register(key, text),
    { ...reason(key + ".rule", key, source), premises },
  ];
export const rule = withRule(claim);
export const decide = withRule(decision);
export const read = (claim: string) => call("explain", { claim });
export const save = (...edits: Edit[]) => call("apply_edits", { edits });
export const preview = (...edits: Edit[]) => call("preview_edits", { edits });
