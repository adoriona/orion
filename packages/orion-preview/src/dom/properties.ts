export type ValueKind =
  | "keyword"
  | "dimension"
  | "lengthPercentageAuto"
  | "lengthPercentage"
  | "radius"
  | "factor"
  | "opacity"
  | "color"
  | "fontSize"
  | "fontFamily"
  | "lineHeight"
  | "motion";

type Entry = [string, ValueKind];

const SIDES = ["top", "right", "bottom", "left"];
const AXES = ["width", "height"];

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
  ["border-radius", "radius"],
  ["font-size", "fontSize"],
  ["font-family", "fontFamily"],
  ["font-weight", "factor"],
  ["line-height", "lineHeight"],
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
  ["transform", "motion"],
  ...each(SIDES, (side) => `margin-${side}`, "lengthPercentageAuto"),
  ...each(SIDES, (side) => `padding-${side}`, "lengthPercentage"),
  ...each(SIDES, (side) => `border-${side}-width`, "lengthPercentage"),
  ...each(SIDES, (side) => side, "lengthPercentageAuto"),
  ...each(AXES, (axis) => `min-${axis}`, "lengthPercentageAuto"),
  ...each(AXES, (axis) => `max-${axis}`, "lengthPercentageAuto"),
  ...each(AXES, (axis) => axis, "dimension"),
]);
