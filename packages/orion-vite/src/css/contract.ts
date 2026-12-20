export const TABLE_VERSION = 0;

export const CONTRACT_VERSION = 1;

export const PROPERTY_SINCE = new Map([
  ["direction", 1],
  ["overflow", 1],
  ["overflow-x", 1],
  ["overflow-y", 1],
]);

export const CONTRACT_LATER = new Set([
  "font-family",
  "font-weight",
  "font-style",
  "letter-spacing",
  "text-transform",
  "white-space",
  "text-overflow",
  "text-shadow",
  "z-index",
  "aspect-ratio",
  "background-image",
  "box-shadow",
  "outline",
  "transition",
  "animation",
  "transform",
  "grid-template-columns",
  "grid-template-rows",
  "grid-column",
  "grid-row",
]);

export const SIDES = ["top", "right", "bottom", "left"];

export const OVERFLOW_VALUES = ["visible", "hidden", "clip", "scroll", "auto"];

export const DISPLAY_VALUES = new Set(["flex", "block", "none"]);
export const DISPLAY_LATER = "grid";

export const POSITION_VALUES = new Map([
  ["relative", "relative"],
  ["absolute", "absolute"],
  ["static", "relative"],
]);

export const BORDER_STYLE_VALUES = new Set(["solid", "none"]);
export const BORDER_SOLID = "solid";
export const BORDER_NONE = "none";
export const UNSUPPORTED_BORDER_STYLES = new Set([
  "dashed",
  "dotted",
  "double",
  "groove",
  "ridge",
  "inset",
  "outset",
]);

export const SUPPORTED_PSEUDO_CLASSES = new Set(["hover", "active", "first-child", "last-child"]);
export const PSEUDO_CLASSES_LATER = new Set([
  "focus",
  "focus-visible",
  "disabled",
  "checked",
  "nth-child",
  "not",
]);
export const ROOT_PSEUDO_CLASS = "root";
export const ROOT_TAG = "root";
