import * as stylex from "@stylexjs/stylex";
const phone = "@media (max-width: 760px)";
const tablet = "@media (max-width: 980px)";
const mono = '"IBM Plex Mono", monospace';
const line = "#dededb";
const ink = "#191919";
const accent = "#b73a13";
const subtle = "#60605e";

export const overview = stylex.create({
  hero: {
    display: "grid",
    gridTemplateColumns: { default: "minmax(0, 1.24fr) minmax(0,1fr)", [phone]: "1fr" },
    alignItems: "center",
    gap: { default: "6%", [phone]: 22 },
    paddingBlock: { default: "clamp(44px,5vw,76px) 36px", [phone]: "48px 24px" },
  },
  title: {
    fontSize: { default: "clamp(46px,6.2vw,84px)", [phone]: "clamp(36px,11.6vw,72px)" },
    fontWeight: 510,
    lineHeight: 1,
    letterSpacing: "-.049em",
    textWrap: "balance",
  },
  intro: {
    fontSize: { default: "clamp(17px,1.48vw,20px)", [phone]: 17 },
    maxWidth: "25em",
    lineHeight: 1.43,
    color: "#3d3d3b",
    letterSpacing: "-.024em",
    textWrap: "pretty",
  },
  calls: {
    display: "flex",
    alignItems: "center",
    flexWrap: "wrap",
    gap: { default: 28, [tablet]: 18 },
    marginTop: 22,
  },
  call: {
    display: "inline-flex",
    alignItems: "center",
    gap: 7,
    fontSize: { default: 15, [tablet]: 14 },
    fontWeight: 540,
    color: { default: ink, ":hover": accent },
  },
  secondary: { color: { default: subtle, ":hover": accent } },
  figure: { margin: 0, paddingBottom: { default: 28, [phone]: 18 } },
  plot: { position: "relative", width: "100%", height: "clamp(186px,min(26vw,40vh),372px)" },
  layer: { position: "absolute", inset: 0, width: "100%", height: "100%", pointerEvents: "none" },
  legend: {
    display: "grid",
    gridTemplateColumns: "repeat(3,1fr)",
    fontFamily: mono,
    fontSize: { default: 14, [phone]: 12 },
    color: subtle,
    textAlign: "center",
    marginTop: 10,
  },
  transport: {
    display: "grid",
    gridTemplateColumns: { default: "auto 1fr auto", [phone]: "1fr auto" },
    alignItems: "center",
    gap: { default: 24, [phone]: "6px 12px" },
    marginTop: { default: 28, [phone]: 18 },
  },
  controls: { display: "flex", alignItems: "center" },
  counter: { fontFamily: mono, fontSize: 13, color: subtle, whiteSpace: "nowrap" },
  status: {
    gridColumn: { default: "auto", [phone]: "1 / -1" },
    gridRow: { default: "auto", [phone]: 1 },
    fontSize: { default: 16, [phone]: 15 },
    letterSpacing: "-.017em",
    lineHeight: 1.45,
    minHeight: { default: 0, [phone]: "3em", "@media (max-width: 375px)": "4.4em" },
    textWrap: "pretty",
  },
  rule: {
    borderTopColor: line,
    borderTopWidth: 1,
    borderTopStyle: "solid",
    paddingBlock: { default: "52px 60px", [phone]: "34px 40px" },
  },
  columns: {
    display: "grid",
    gridTemplateColumns: { default: "minmax(0,37fr) minmax(0,58fr)", [phone]: "minmax(0,1fr)" },
    columnGap: "5%",
    rowGap: 22,
  },
  heading: {
    fontWeight: 550,
    lineHeight: 1.1,
    fontSize: { default: "clamp(27px,2.4vw,34px)", [phone]: 26 },
    letterSpacing: "-.041em",
    textWrap: "balance",
  },
  text: {
    fontSize: { default: 17, [tablet]: 16 },
    lineHeight: 1.55,
    letterSpacing: "-.014em",
    color: "#424242",
    textWrap: "pretty",
    marginTop: 15,
  },
  first: { marginTop: 0 },
  small: { fontSize: 15, color: subtle },
  eyebrow: {
    color: subtle,
    fontSize: 13,
    fontFamily: mono,
    letterSpacing: "0",
    lineHeight: 1.5,
  },
});
