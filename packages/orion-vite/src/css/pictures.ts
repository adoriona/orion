import { NONE, SIDES } from "./contract.ts";
import { fail } from "./lint-error.ts";
import {
  badImage,
  badSlice,
  BORDER_IMAGE_OUTSET_LATER,
  BORDER_IMAGE_PARTS,
  borderImageRepeatLater,
  emptyUrl,
  NEGATIVE_LENGTH,
  takesOneToFour,
  viewBoxArity,
  viewBoxShape,
} from "./messages.ts";
import { parseFunction, splitTopLevel } from "./parse-function.ts";
import { parseLength } from "./parse-length.ts";
import { parseNumber } from "./parse-number.ts";
import { splitValue } from "./split-value.ts";
import type { Declaration, Expander, Value } from "./types.ts";

const QUOTED = /^(["'])(.*)\1$/s;
const URL = "url";
const FILL = "fill";
const STRETCH = "stretch";
const PERCENT = "%";
const NUMBER = /^-?\d*\.?\d+$/;
const SOURCE = "border-image-source";
const SLICE = "border-image-slice";
const WIDTH = "border-image-width";
const WHOLE_SLICE: Value = { list: [{ pct: 100 }, { pct: 100 }, { pct: 100 }, { pct: 100 }] };
const BORDER_WIDTHS: Value = { list: [1, 1, 1, 1] };
const FULL_PERCENT = 100;

/** Pixels and percent of a side, added up. */
type Offset = [px: number, pct: number];

function parseImage(token: string): Value {
  if (token === NONE) return NONE;
  const call = parseFunction(token);
  if (call?.name !== URL) return fail(badImage(token));
  const url = QUOTED.exec(call.body)?.[2] ?? call.body;
  return url ? { url } : fail(emptyUrl(token));
}

function fourSides<T>(prop: string, tokens: string[], parse: (token: string) => T): T[] {
  if (tokens.length < 1 || tokens.length > SIDES.length) fail(takesOneToFour(prop));
  const [t, r = t, b = t, l = r] = tokens;
  return [t, r, b, l].map(parse);
}

const positive = (value: number, token: string): number =>
  value < 0 ? fail(NEGATIVE_LENGTH(token)) : value;

function sliceSide(token: string): Value {
  if (token.endsWith(PERCENT)) return { pct: positive(parseNumber(token) * FULL_PERCENT, token) };
  return NUMBER.test(token) ? positive(Number(token), token) : fail(badSlice(token));
}

function slice(tokens: string[]): Declaration {
  const filled = tokens.includes(FILL);
  const sides = tokens.filter((token) => token !== FILL);
  const items = fourSides(SLICE, sides, sliceSide);
  return [SLICE, { list: filled ? [...items, FILL] : items }];
}

function widthSide(token: string): Value {
  if (NUMBER.test(token)) return positive(Number(token), token);
  const length = parseLength(token, { auto: true, percent: false });
  if (typeof length === "object") positive(Object.values(length)[0] as number, token);
  return length;
}

const width = (tokens: string[]): Declaration => [
  WIDTH,
  { list: fourSides(WIDTH, tokens, widthSide) },
];

function checkRepeat(tokens: string[]): void {
  const other = tokens.find((token) => token !== STRETCH);
  if (other) fail(borderImageRepeatLater(other));
}

export const borderImageSource: Expander = ({ prop, single }) => [[prop, parseImage(single())]];
export const borderImageSlice: Expander = ({ tokens }) => [slice(tokens)];
export const borderImageWidth: Expander = ({ tokens }) => [width(tokens)];
export const borderImageRepeat: Expander = ({ tokens }) => {
  checkRepeat(tokens);
  return [];
};

const isRepeat = (token: string): boolean => /^(?:stretch|repeat|round|space)$/.test(token);
const isSource = (token: string): boolean => token === NONE || parseFunction(token) !== undefined;

export const borderImage: Expander = ({ tokens }) => {
  const spaced = splitTopLevel(tokens.join(" "), "/").map(splitValue);
  const sources = spaced.flat().filter(isSource);
  checkRepeat(spaced.flat().filter(isRepeat));
  if (sources.length > 1 || spaced.length > 3) fail(BORDER_IMAGE_PARTS);
  const [slices, widths, outsets] = spaced.map((part) =>
    part.filter((token) => !isSource(token) && !isRepeat(token)),
  );
  if (outsets?.length) fail(BORDER_IMAGE_OUTSET_LATER);
  return [
    [SOURCE, parseImage(sources[0] ?? NONE)],
    slices.length > 0 ? slice(slices) : [SLICE, WHOLE_SLICE],
    widths?.length ? width(widths) : [WIDTH, BORDER_WIDTHS],
  ];
};

function offset(token: string): Offset {
  const length = parseLength(token);
  if (typeof length === "object" && "px" in length) return [length.px, 0];
  if (typeof length === "object" && "pct" in length) return [0, length.pct];
  return fail(viewBoxShape(token));
}

const minus = (a: Offset, b: Offset, c: Offset): Offset => [a[0] - b[0] - c[0], a[1] - b[1] - c[1]];

const VIEW_BOXES = new Map<string, (sides: Offset[]) => Offset[]>([
  ["xywh", (sides) => sides],
  [
    "inset",
    ([t, r = t, b = t, l = r]) => {
      const whole: Offset = [0, FULL_PERCENT];
      return [l, t, minus(whole, l, r), minus(whole, t, b)];
    },
  ],
]);

/** The piece of an `<img>`'s picture to show: x, y, width and height, each in pixels plus percent. */
export const objectViewBox: Expander = ({ prop, tokens }) => {
  const text = tokens.join(" ");
  if (text === NONE) return [[prop, NONE]];
  const call = parseFunction(text);
  const toBox = VIEW_BOXES.get(call?.name ?? "");
  if (!call || !toBox) return fail(viewBoxShape(text));
  const sides = call.body.split(/\s+/).map(offset);
  const exact = call.name === "xywh" ? sides.length === 4 : sides.length <= 4;
  return exact ? [[prop, { view_box: toBox(sides) }]] : fail(viewBoxArity(text));
};
