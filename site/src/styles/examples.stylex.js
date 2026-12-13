import * as stylex from "@stylexjs/stylex";
const phone = "@media (max-width: 760px)";
const tablet = "@media (max-width: 980px)";
const mono = '"IBM Plex Mono", monospace';
const line = "#dededb";
const ink = "#191919";
const accent = "#b73a13";
const subtle = "#60605e";

export const examples = stylex.create({
  lead: { paddingBlock: { default: "74px 54px", [phone]: "44px 36px" } },
  deck: {
    maxWidth: "36em",
    fontSize: { default: 22, [phone]: 18 },
    lineHeight: 1.5,
    letterSpacing: "-.015em",
    color: "#424242",
    marginTop: 16,
    textWrap: "pretty",
  },
  cases: { marginBottom: { default: 90, [phone]: 52 } },
  row: {
    display: "grid",
    alignItems: "center",
    gridTemplateColumns: {
      default: "178px minmax(0,1fr) 164px 22px",
      [tablet]: "178px minmax(0,1fr) 138px 22px",
      [phone]: "1fr auto",
    },
    columnGap: "3%",
    rowGap: 9,
    borderTopColor: line,
    borderTopWidth: 1,
    borderTopStyle: "solid",
    paddingBlock: { default: 26, [phone]: 24 },
    color: { default: ink, ":hover": accent },
  },
  caseName: {
    fontSize: { default: 25, [tablet]: 22 },
    letterSpacing: "-.03em",
    lineHeight: 1.15,
    fontWeight: 530,
  },
  item: { gridColumn: { default: 2, [phone]: "1 / -1" }, gridRow: { default: 1, [phone]: 2 } },
  method: {
    fontFamily: mono,
    fontSize: { default: 13, [tablet]: 12 },
    color: subtle,
    textAlign: "right",
    display: { default: "block", [phone]: "none" },
  },
  line: {
    display: "flex",
    justifyContent: "space-between",
    alignItems: "center",
    flexWrap: "wrap",
    gap: 10,
  },
  indexTitle: { marginBottom: 28 },
  summary: {
    maxWidth: "37em",
    fontSize: 16,
    letterSpacing: "-.01em",
    lineHeight: 1.5,
    marginTop: 7,
    color: "#555554",
    textWrap: "pretty",
  },
  caseTitle: {
    fontSize: { default: "clamp(50px,5.2vw,74px)", [phone]: 38 },
    maxWidth: "18em",
    marginTop: 24,
  },
  back: {
    display: "inline-flex",
    alignItems: "center",
    gap: 7,
    color: { default: accent, ":hover": ink },
    fontSize: 16,
  },
  subheading: {
    fontWeight: 500,
    letterSpacing: "-.035em",
    lineHeight: 1.1,
    fontSize: 26,
    marginBottom: 16,
    textWrap: "balance",
  },
  program: { minWidth: 0, alignSelf: "start" },
  prompt: {
    fontSize: { default: 24, [phone]: 21 },
    lineHeight: 1.32,
    fontWeight: 500,
    letterSpacing: "-.03em",
    marginTop: 12,
    textWrap: "pretty",
  },
  disclosure: { marginTop: 24 },
  source: { cursor: "pointer", color: accent, fontSize: 16, fontWeight: 500 },
  notebook: {
    display: "grid",
    gridTemplateColumns: { default: "minmax(0,1.08fr) minmax(0,1fr)", [phone]: "minmax(0,1fr)" },
    gap: { default: "8%", [phone]: 24 },
    alignItems: "start",
  },
  dated: { fontFamily: mono, color: accent, fontSize: 14, marginBottom: 15 },
  action: {
    display: "inline-flex",
    alignItems: "center",
    gap: 10,
    fontSize: 16,
    fontWeight: 500,
    color: { default: accent, ":hover": ink },
    textAlign: "left",
    minHeight: 44,
  },
  pager: { display: "flex", alignItems: "center", gap: 20, flexWrap: "wrap", marginTop: 18 },
  record: { borderTopStyle: "solid", borderTopColor: line, borderTopWidth: 1, paddingTop: 20, marginTop: 28 },
  caseFoot: {
    paddingTop: 30,
    paddingBottom: 16,
    borderTopStyle: "solid",
    borderTopWidth: 1,
    borderTopColor: line,
  },
  reply: { marginTop: 24 },
});
