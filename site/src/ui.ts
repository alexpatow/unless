import * as stylex from "@stylexjs/stylex";
export { s, o } from "../.generated/styles.json";
export { icon } from "./icons";

export function cls(...styles: Parameters<typeof stylex.attrs>) {
  return stylex.attrs(...styles).class ?? "";
}

export const description =
  "Unless is a Rust library that tracks what needs to be true for an idea to work. When evidence changes, see what becomes possible and what no longer holds.";
