import { AUTO, type Length, length, lengthOrAuto } from "./length.ts";
import { transform, transformOrigin, type TransformValue } from "./transform-values.ts";

type Offset = [px: number, pct: number];
export type StyleValue =
  number | Length | typeof NONE | TransformValue | { view_box: Offset[] } | { list: Length[] };
type Parser = (value: string | number) => StyleValue | undefined;

const NONE = "none";
const VIEW_BOX = /^(xywh|inset)\(([^()]+)\)$/;
const BOX_SIDES = 4;
const INTEGER = /^[-+]?\d+$/;
const orMore =
  (parse: (value: string | number) => Length | undefined): Parser =>
  (value) => {
    const parsed = parse(value);
    const negative = typeof parsed === "object" && Object.values(parsed)[0] < 0;
    return negative ? undefined : parsed;
  };
const size = orMore(lengthOrAuto);

const zIndex: Parser = (value) => {
  if (value === AUTO) return AUTO;
  return INTEGER.test(String(value)) ? Number(value) : undefined;
};

const opacity: Parser = (value) => {
  const amount = Number(value);
  return Number.isFinite(amount) ? amount : undefined;
};

const offset = (text: string): Offset | undefined => {
  const parsed = length(text);
  if (typeof parsed !== "object" || "em" in parsed) return undefined;
  return "px" in parsed ? [parsed.px, 0] : [0, parsed.pct];
};

const rest = (before: Offset, after: Offset): Offset => [
  -before[0] - after[0],
  100 - before[1] - after[1],
];

const objectViewBox: Parser = (value) => {
  if (value === NONE) return NONE;
  const [, shape, body = ""] = VIEW_BOX.exec(String(value)) ?? [];
  const sides = body.trim().split(/\s+/).map(offset);
  const [a, b = a, c = a, d = b] = sides;
  if (!a || !b || !c || !d || sides.includes(undefined) || sides.length > BOX_SIDES)
    return undefined;
  if (shape === "inset") return { view_box: [d, a, rest(d, b), rest(a, c)] };
  return sides.length === BOX_SIDES ? { view_box: [a, b, c, d] } : undefined;
};

export const STYLE_PARSERS = {
  top: lengthOrAuto,
  right: lengthOrAuto,
  bottom: lengthOrAuto,
  left: lengthOrAuto,
  width: size,
  height: size,
  "min-width": size,
  "min-height": size,
  "max-width": size,
  "max-height": size,
  "font-size": orMore(length),
  "z-index": zIndex,
  opacity,
  transform,
  "transform-origin": transformOrigin,
  "object-view-box": objectViewBox,
} satisfies Record<string, Parser>;
