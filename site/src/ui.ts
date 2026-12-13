import * as stylex from "@stylexjs/stylex";
export { s, o } from "../.generated/styles.json";
export { icon } from "./icons";

export function cls(...styles: Parameters<typeof stylex.attrs>) {
  return stylex.attrs(...styles).class ?? "";
}

export const description =
  "Unless is an MCP server that remembers the evidence behind your decisions. Ask your AI assistant what you already know, what still needs to be true and what a new finding makes possible.";
