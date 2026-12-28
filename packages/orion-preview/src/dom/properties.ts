export type ValueKind =
  | "keyword"
  | "dimension"
  | "lengthPercentageAuto"
  | "lengthPercentage"
  | "length"
  | "factor"
  | "opacity"
  | "color"
  | "fontSize"
  | "fontFamily"
  | "lineHeight"
  | "motion"
  | "image"
  | "tracks"
  | "parts";

type Entry = [string, ValueKind];

export const TINT = "-orion-tint";
export const BORDER_IMAGE_SOURCE = "border-image-source";
export const ANIMATION_NAME = "animation-name";
const ANIMATION_PARTS = [
  "duration",
  "timing-function",
  "delay",
  "iteration-count",
  "direction",
  "fill-mode",
  "play-state",
];
const SIDES = ["top", "right", "bottom", "left"];
const AXES = ["width", "height"];
const GRID_AXES = ["column", "row"];

const each = (names: string[], name: (part: string) => string, kind: ValueKind): Entry[] =>
  names.map((part) => [name(part), kind]);

export const PROPERTY_KINDS: ReadonlyMap<string, ValueKind> = new Map<string, ValueKind>([
  ["display", "keyword"],
  ["position", "keyword"],
  ["flex-direction", "keyword"],
  ["flex-wrap", "keyword"],
  ["justify-content", "keyword"],
  ["align-items", "keyword"],
  ["align-self", "keyword"],
  ["align-content", "keyword"],
  ["flex-grow", "factor"],
  ["flex-shrink", "factor"],
  ["flex-basis", "dimension"],
  ["background-color", "color"],
  ["color", "color"],
  ["border-color", "color"],
  ["border-radius", "length"],
  ["font-size", "fontSize"],
  ["font-family", "fontFamily"],
  ["font-weight", "factor"],
  ["line-height", "lineHeight"],
  ["letter-spacing", "length"],
  ["text-align", "keyword"],
  ["direction", "keyword"],
  ["overflow-x", "keyword"],
  ["overflow-y", "keyword"],
  ["opacity", "opacity"],
  ["row-gap", "lengthPercentage"],
  ["column-gap", "lengthPercentage"],
  ["transition-property", "motion"],
  ["transition-duration", "motion"],
  ["transition-timing-function", "motion"],
  ["transition-delay", "motion"],
  ["transform", "parts"],
  ["transform-origin", "parts"],
  [ANIMATION_NAME, "motion"],
  ...each(ANIMATION_PARTS, (part) => `animation-${part}`, "motion"),
  ["object-view-box", "motion"],
  [TINT, "color"],
  [BORDER_IMAGE_SOURCE, "image"],
  ["border-image-slice", "parts"],
  ["border-image-width", "parts"],
  ["z-index", "parts"],
  ["white-space", "keyword"],
  ["text-overflow", "keyword"],
  ["pointer-events", "keyword"],
  ["image-rendering", "keyword"],
  ["justify-items", "keyword"],
  ["justify-self", "keyword"],
  ["grid-auto-flow", "keyword"],
  ...each(GRID_AXES, (axis) => `grid-template-${axis}s`, "tracks"),
  ...each(GRID_AXES, (axis) => `grid-auto-${axis}s`, "tracks"),
  ...each(GRID_AXES, (axis) => `grid-${axis}-start`, "parts"),
  ...each(GRID_AXES, (axis) => `grid-${axis}-end`, "parts"),
  ...each(SIDES, (side) => `margin-${side}`, "lengthPercentageAuto"),
  ...each(SIDES, (side) => `padding-${side}`, "lengthPercentage"),
  ...each(SIDES, (side) => `border-${side}-width`, "lengthPercentage"),
  ...each(SIDES, (side) => `border-${side}-color`, "color"),
  ...each(SIDES, (side) => side, "lengthPercentageAuto"),
  ...each(AXES, (axis) => `min-${axis}`, "lengthPercentageAuto"),
  ...each(AXES, (axis) => `max-${axis}`, "lengthPercentageAuto"),
  ...each(AXES, (axis) => axis, "dimension"),
]);

/** Written side by side, so that the last declaration wins whatever its order in the style. */
export const LONGHANDS: ReadonlyMap<string, readonly string[]> = new Map([
  ["border-color", SIDES.map((side) => `border-${side}-color`)],
]);
