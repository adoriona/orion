type Length = "auto" | { px: number } | { pct: number } | { em: number };
type Offset = [px: number, pct: number];
export type StyleValue =
  number | Length | typeof NONE | { translate: Length[] } | { view_box: Offset[] };
type Parser = (value: string | number) => StyleValue | undefined;

const AUTO = "auto";
const NONE = "none";
const REM_PX = 16;
const LENGTH = /^([-+]?(?:\d+\.?\d*|\.\d+)(?:e[-+]?\d+)?)(px|%|em|rem)$/;
const TRANSLATE = /^translate([XY]?)\(([^()]+)\)$/;
const VIEW_BOX = /^(xywh|inset)\(([^()]+)\)$/;
const BOX_SIDES = 4;
const ZERO: Length = { px: 0 };
const UNITS: Record<string, (amount: number) => Length> = {
  px: (amount) => ({ px: amount }),
  rem: (amount) => ({ px: amount * REM_PX }),
  em: (amount) => ({ em: amount }),
  "%": (amount) => ({ pct: amount }),
};

/** Numbers are pixels, as in React. */
function length(value: string | number): Length | undefined {
  const amount = Number(value);
  if (typeof value === "number" || amount === 0)
    return Number.isFinite(amount) ? { px: amount } : undefined;
  const match = LENGTH.exec(value);
  return UNITS[match?.[2] ?? ""]?.(Number(match?.[1]));
}

const lengthOrAuto: Parser = (value) => (value === AUTO ? AUTO : length(value));

const size: Parser = (value) => {
  const parsed = lengthOrAuto(value);
  const negative = typeof parsed === "object" && Object.values(parsed)[0] < 0;
  return negative ? undefined : parsed;
};

const opacity: Parser = (value) => {
  const amount = Number(value);
  return Number.isFinite(amount) ? amount : undefined;
};

const transform: Parser = (value) => {
  if (value === NONE) return { translate: [ZERO, ZERO] };
  const match = TRANSLATE.exec(String(value));
  if (!match) return undefined;
  const [, axis, body = ""] = match;
  const lengths = body.split(",").map((part) => length(part.trim()));
  if (lengths.length > (axis ? 1 : 2) || lengths.includes(undefined)) return undefined;
  const [first = ZERO, second = ZERO] = lengths;
  return { translate: axis === "Y" ? [ZERO, first] : [first, second] };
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
  opacity,
  transform,
  "object-view-box": objectViewBox,
} satisfies Record<string, Parser>;
