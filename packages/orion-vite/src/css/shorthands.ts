import {
  BORDER_NONE,
  BORDER_SOLID,
  BORDER_STYLE_VALUES,
  OVERFLOW_VALUES,
  SIDES,
  UNSUPPORTED_BORDER_STYLES,
} from "./contract.ts";
import { fail } from "./lint-error.ts";
import {
  BACKGROUND_LAYERS_LATER,
  GAP_ARITY,
  OVERFLOW_ARITY,
  unsupportedKeyword,
  takesOneToFour,
  unsupportedBorderStyle,
  unsupportedBorderStyleProperty,
} from "./messages.ts";
import { parseColor } from "./parse-color.ts";
import { parseLength } from "./parse-length.ts";
import { parseNumber } from "./parse-number.ts";
import type { Declaration, Expander, Value } from "./types.ts";

const BORDER_WIDTHS = SIDES.map((side) => `border-${side}-width`);
const LOOKS_LIKE_LENGTH = /^-?\d|^\./;
const FLEX_KEYWORDS = new Map<string, () => Declaration[]>([
  [
    "none",
    () => [
      ["flex-grow", 0],
      ["flex-shrink", 0],
      ["flex-basis", "auto"],
    ],
  ],
  [
    "auto",
    () => [
      ["flex-grow", 1],
      ["flex-shrink", 1],
      ["flex-basis", "auto"],
    ],
  ],
]);

type TokenParser = (token: string) => Value;

function boxSides(prefix: string, suffix: string, tokens: string[], parse: TokenParser) {
  if (tokens.length < 1 || tokens.length > 4) fail(takesOneToFour(prefix));
  const [t, r = t, b = t, l = r] = tokens;
  return [t, r, b, l].map((tok, i): Declaration => [`${prefix}-${SIDES[i]}${suffix}`, parse(tok)]);
}

const allBorderWidths = (width: Value): Declaration[] =>
  BORDER_WIDTHS.map((w): Declaration => [w, width]);

export const margin: Expander = ({ tokens }) =>
  boxSides("margin", "", tokens, (t) => parseLength(t, { auto: true }));

export const padding: Expander = ({ tokens }) =>
  boxSides("padding", "", tokens, (t) => parseLength(t));

export const inset: Expander = ({ tokens }) =>
  boxSides("inset", "", tokens, (t) => parseLength(t, { auto: true })).map(
    ([k, v]): Declaration => [k.replace("inset-", ""), v],
  );

export const borderWidth: Expander = ({ tokens }) =>
  boxSides("border", "-width", tokens, (t) => parseLength(t, { percent: false }));

export const gap: Expander = ({ tokens }) => {
  if (tokens.length < 1 || tokens.length > 2) fail(GAP_ARITY);
  const [row, col = row] = tokens;
  return [
    ["row-gap", parseLength(row)],
    ["column-gap", parseLength(col)],
  ];
};

export const overflow: Expander = ({ prop, tokens }) => {
  if (tokens.length < 1 || tokens.length > 2) fail(OVERFLOW_ARITY);
  const bad = tokens.find((token) => !OVERFLOW_VALUES.includes(token));
  if (bad) fail(unsupportedKeyword(prop, bad));
  const [x, y = x] = tokens;
  return [
    ["overflow-x", x],
    ["overflow-y", y],
  ];
};

export const flex: Expander = ({ tokens }) => {
  const keyword = tokens.length === 1 ? FLEX_KEYWORDS.get(tokens[0]) : undefined;
  if (keyword) return keyword();
  const [grow, shrink = "1", basis = "0%"] = tokens;
  return [
    ["flex-grow", parseNumber(grow)],
    ["flex-shrink", parseNumber(shrink)],
    ["flex-basis", parseLength(basis, { auto: true })],
  ];
};

export const borderStyle: Expander = ({ single }) => {
  const k = single();
  return BORDER_STYLE_VALUES.has(k) ? [] : fail(unsupportedBorderStyleProperty(k));
};

export const border: Expander = ({ tokens }) => {
  if (tokens.length === 1 && tokens[0] === BORDER_NONE) return allBorderWidths({ px: 0 });
  let width: Value = { px: 1 };
  let color: Value | undefined;
  for (const t of tokens) {
    if (t === BORDER_SOLID) continue;
    if (UNSUPPORTED_BORDER_STYLES.has(t)) fail(unsupportedBorderStyle(t));
    if (LOOKS_LIKE_LENGTH.test(t)) width = parseLength(t, { percent: false });
    else color = parseColor(t);
  }
  const out = allBorderWidths(width);
  if (color) out.push(["border-color", color]);
  return out;
};

export const background: Expander = ({ tokens }) => {
  if (tokens.length === 1) return [["background-color", parseColor(tokens[0])]];
  return fail(BACKGROUND_LAYERS_LATER);
};
