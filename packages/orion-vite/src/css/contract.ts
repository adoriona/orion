export const TABLE_VERSION = 0;

export const CONTRACT_VERSION = 4;

export const PROPERTY_SINCE = new Map([
  ["direction", 1],
  ["overflow", 1],
  ["overflow-x", 1],
  ["overflow-y", 1],
  ["transition", 2],
  ["transition-property", 2],
  ["transition-duration", 2],
  ["transition-timing-function", 2],
  ["transition-delay", 2],
  ["transform", 2],
  ["font-family", 3],
  ["font-weight", 3],
  ["object-view-box", 4],
  ["border-image", 4],
  ["border-image-source", 4],
  ["border-image-slice", 4],
  ["border-image-width", 4],
  ["border-image-repeat", 4],
  ["-orion-tint", 4],
]);

export const CONTRACT_LATER = new Set([
  "font-style",
  "letter-spacing",
  "text-transform",
  "white-space",
  "text-overflow",
  "text-shadow",
  "z-index",
  "aspect-ratio",
  "background-image",
  "border-image-outset",
  "object-fit",
  "object-position",
  "image-rendering",
  "box-shadow",
  "outline",
  "animation",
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

export const SUPPORTED_PSEUDO_CLASSES = new Set([
  "hover",
  "active",
  "first-child",
  "last-child",
  "focus",
  "focus-visible",
  "focus-within",
  "disabled",
]);
export const PSEUDO_SINCE = new Map([
  ["focus", 2],
  ["focus-visible", 2],
  ["focus-within", 2],
  ["disabled", 2],
]);
export const PSEUDO_CLASSES_LATER = new Set(["checked", "nth-child", "not"]);
export const ROOT_PSEUDO_CLASS = "root";
export const ROOT_TAG = "root";

export const NONE = "none";
export const ALL_PROPERTIES = "all";
export const ANIMATABLE = [
  "opacity",
  "color",
  "background-color",
  "border-color",
  "transform",
  "-orion-tint",
];
export const EASE = [0.25, 0.1, 0.25, 1];
export const EASINGS = new Map([
  ["ease", EASE],
  ["linear", [0, 0, 1, 1]],
  ["ease-in", [0.42, 0, 1, 1]],
  ["ease-out", [0, 0, 0.58, 1]],
  ["ease-in-out", [0.42, 0, 0.58, 1]],
]);
export const TRANSFORMS_LATER = new Set([
  "scale",
  "scaleX",
  "scaleY",
  "rotate",
  "skew",
  "skewX",
  "skewY",
  "matrix",
  "translate3d",
  "perspective",
]);
