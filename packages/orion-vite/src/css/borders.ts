import {
  BORDER_NONE,
  BORDER_SOLID,
  BORDER_STYLE_VALUES,
  SIDES,
  UNSUPPORTED_BORDER_STYLES,
} from "./contract.ts";
import { fail } from "./lint-error.ts";
import { takesOneToFour, unsupportedBorderStyle } from "./messages.ts";
import { parseColor } from "./parse-color.ts";
import { parseLength } from "./parse-length.ts";
import type { Declaration, Expander, Value } from "./types.ts";

const LOOKS_LIKE_LENGTH = /^-?\d|^\./;
const ZERO: Value = { px: 0 };
const DEFAULT_WIDTH: Value = { px: 1 };
const COLOR = "border-color";

const widthOf = (side: string): string => `border-${side}-width`;
const colorOf = (side: string): string => `border-${side}-color`;

export function fourSides<T>(prop: string, tokens: string[], parse: (token: string) => T): T[] {
  if (tokens.length < 1 || tokens.length > SIDES.length) fail(takesOneToFour(prop));
  const [t, r = t, b = t, l = r] = tokens;
  return [t, r, b, l].map(parse);
}

const width = (token: string): Value => parseLength(token, { percent: false });

export const borderSideWidth: Expander = ({ prop, single }) => [[prop, width(single())]];

export const borderWidth: Expander = ({ prop, tokens }) =>
  fourSides(prop, tokens, width).map((value, i): Declaration => [widthOf(SIDES[i]), value]);

export const borderColor: Expander = ({ prop, tokens }) => {
  if (new Set(tokens).size === 1 && tokens.length <= SIDES.length)
    return [[COLOR, parseColor(tokens[0])]];
  return fourSides(prop, tokens, parseColor).map((value, i): Declaration => [
    colorOf(SIDES[i]),
    value,
  ]);
};

/** `none` hides a side by taking its width; `solid` is how every border looks. */
function styled(side: string, token: string): Declaration[] {
  if (!BORDER_STYLE_VALUES.has(token)) fail(unsupportedBorderStyle(token));
  return token === BORDER_NONE ? [[widthOf(side), ZERO]] : [];
}

export const borderStyle: Expander = ({ prop, tokens }) =>
  fourSides(prop, tokens, (token) => token).flatMap((token, i) => styled(SIDES[i], token));

export const borderSideStyle =
  (side: string): Expander =>
  ({ single }) =>
    styled(side, single());

interface BorderParts {
  width: Value;
  color?: Value;
}

function borderParts(tokens: string[]): BorderParts {
  if (tokens.length === 1 && tokens[0] === BORDER_NONE) return { width: ZERO };
  const parts: BorderParts = { width: DEFAULT_WIDTH };
  for (const token of tokens) {
    if (token === BORDER_SOLID) continue;
    if (UNSUPPORTED_BORDER_STYLES.has(token)) fail(unsupportedBorderStyle(token));
    if (LOOKS_LIKE_LENGTH.test(token)) parts.width = width(token);
    else parts.color = parseColor(token);
  }
  return parts;
}

export const border: Expander = ({ tokens }) => {
  const parts = borderParts(tokens);
  const out = SIDES.map((side): Declaration => [widthOf(side), parts.width]);
  if (parts.color) out.push([COLOR, parts.color]);
  return out;
};

export const borderSide =
  (side: string): Expander =>
  ({ tokens }) => {
    const parts = borderParts(tokens);
    const out: Declaration[] = [[widthOf(side), parts.width]];
    if (parts.color) out.push([colorOf(side), parts.color]);
    return out;
  };
