import { OVERFLOW_VALUES, SIDES } from "./contract.ts";
import { fourSides } from "./borders.ts";
import { fail } from "./lint-error.ts";
import {
  BACKGROUND_LAYERS_LATER,
  GAP_ARITY,
  OVERFLOW_ARITY,
  takesOneOrTwo,
  unsupportedKeyword,
} from "./messages.ts";
import { KEYWORD_PROPERTIES } from "./keywords.ts";
import { parseColor } from "./parse-color.ts";
import { parseLength } from "./parse-length.ts";
import { parseNumber } from "./parse-number.ts";
import type { Declaration, Expander, Value } from "./types.ts";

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

const boxSides = (
  prefix: string,
  suffix: string,
  tokens: string[],
  parse: TokenParser,
): Declaration[] =>
  fourSides(prefix, tokens, parse).map((value, i) => [`${prefix}-${SIDES[i]}${suffix}`, value]);

export const margin: Expander = ({ tokens }) =>
  boxSides("margin", "", tokens, (t) => parseLength(t, { auto: true }));

export const padding: Expander = ({ tokens }) =>
  boxSides("padding", "", tokens, (t) => parseLength(t));

export const inset: Expander = ({ tokens }) =>
  boxSides("inset", "", tokens, (t) => parseLength(t, { auto: true })).map(
    ([k, v]): Declaration => [k.replace("inset-", ""), v],
  );

export const gap: Expander = ({ tokens }) => {
  if (tokens.length < 1 || tokens.length > 2) fail(GAP_ARITY);
  const [row, col = row] = tokens;
  return [
    ["row-gap", parseLength(row)],
    ["column-gap", parseLength(col)],
  ];
};

const PLACED = new Map([
  ["place-content", ["align-content", "justify-content"]],
  ["place-items", ["align-items", "justify-items"]],
  ["place-self", ["align-self", "justify-self"]],
]);

/** The block axis, then the inline one; a single value sets both. */
export const place: Expander = ({ prop, tokens }) => {
  if (tokens.length < 1 || tokens.length > 2) fail(takesOneOrTwo(prop));
  return (PLACED.get(prop) ?? []).map((longhand, i): Declaration => {
    const keyword = tokens[i] ?? tokens[0];
    const known = KEYWORD_PROPERTIES.get(longhand)?.includes(keyword);
    return [longhand, known ? keyword : fail(unsupportedKeyword(prop, keyword))];
  });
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

export const background: Expander = ({ tokens }) => {
  if (tokens.length === 1) return [["background-color", parseColor(tokens[0])]];
  return fail(BACKGROUND_LAYERS_LATER);
};
