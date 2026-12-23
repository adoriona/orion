export const TABLE_VERSION = 0;

export const CONTRACT_VERSION = 4;

export const SIDES = ["top", "right", "bottom", "left"];

const BORDER_SIDES = SIDES.flatMap((side) => [
  `border-${side}`,
  `border-${side}-width`,
  `border-${side}-style`,
  `border-${side}-color`,
]);
const GRID_LINES = ["column", "row"].flatMap((axis) => [
  `grid-template-${axis}s`,
  `grid-auto-${axis}s`,
  `grid-${axis}`,
  `grid-${axis}-start`,
  `grid-${axis}-end`,
]);
const LAYERS_AND_GRID = [
  "z-index",
  "white-space",
  "text-overflow",
  "pointer-events",
  "grid-auto-flow",
  "grid-area",
  "justify-items",
  "justify-self",
  "place-content",
  "place-items",
  "place-self",
];
const ANIMATIONS = [
  "transform-origin",
  "animation",
  "animation-name",
  "animation-duration",
  "animation-timing-function",
  "animation-delay",
  "animation-iteration-count",
  "animation-direction",
  "animation-fill-mode",
  "animation-play-state",
];

export const PROPERTY_SINCE = new Map<string, number>([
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
  ...[...BORDER_SIDES, ...GRID_LINES, ...LAYERS_AND_GRID, ...ANIMATIONS].map(
    (prop): [string, number] => [prop, 4],
  ),
]);

/** Values that came after their property did. */
export const VALUES_SINCE = [
  { prop: "display", value: /^grid$/, since: 4 },
  { prop: "transform", value: /scale|rotate|\)\s*\S/, since: 4 },
];
export const KEYFRAMES_SINCE = 4;

export const CONTRACT_LATER = new Set([
  "font-style",
  "letter-spacing",
  "text-transform",
  "text-shadow",
  "aspect-ratio",
  "background-image",
  "border-image-outset",
  "object-fit",
  "object-position",
  "image-rendering",
  "box-shadow",
  "outline",
  "grid",
  "grid-template",
  "grid-template-areas",
]);

export const OVERFLOW_VALUES = ["visible", "hidden", "clip", "scroll", "auto"];

export const DISPLAY_VALUES = new Set(["flex", "grid", "block", "none"]);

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
export const TRANSFORMS_UNSUPPORTED = new Set([
  "skew",
  "skewX",
  "skewY",
  "matrix",
  "matrix3d",
  "translateZ",
  "translate3d",
  "scaleZ",
  "scale3d",
  "rotateX",
  "rotateY",
  "rotateZ",
  "rotate3d",
  "perspective",
]);
export const PLAY_DIRECTIONS = new Set(["normal", "reverse", "alternate", "alternate-reverse"]);
export const FILL_MODES = new Set([NONE, "forwards", "backwards", "both"]);
export const PLAY_STATES = new Set(["running", "paused"]);
