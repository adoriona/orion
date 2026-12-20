import { OVERFLOW_VALUES } from "./contract.ts";

const CONTENT_ALIGNMENT = [
  "normal",
  "flex-start",
  "flex-end",
  "start",
  "end",
  "center",
  "stretch",
  "space-between",
  "space-around",
  "space-evenly",
];

const ITEM_ALIGNMENT = ["flex-start", "flex-end", "start", "end", "center", "baseline", "stretch"];

export const KEYWORD_PROPERTIES = new Map<string, string[]>([
  ["flex-direction", ["row", "column", "row-reverse", "column-reverse"]],
  ["flex-wrap", ["nowrap", "wrap", "wrap-reverse"]],
  ["justify-content", CONTENT_ALIGNMENT],
  ["align-content", CONTENT_ALIGNMENT],
  ["align-items", ["normal", ...ITEM_ALIGNMENT]],
  ["align-self", ["auto", ...ITEM_ALIGNMENT]],
  ["text-align", ["left", "center", "right", "start", "end"]],
  ["direction", ["ltr", "rtl"]],
  ["overflow-x", OVERFLOW_VALUES],
  ["overflow-y", OVERFLOW_VALUES],
]);
