import { DISPLAY_LATER, DISPLAY_VALUES, POSITION_VALUES } from "./contract.ts";
import { fail } from "./lint-error.ts";
import {
  DISPLAY_GRID_LATER,
  PER_CORNER_RADIUS_LATER,
  unsupportedDisplay,
  unsupportedKeyword,
  unsupportedPosition,
} from "./messages.ts";
import { parseColor } from "./parse-color.ts";
import { parseLength } from "./parse-length.ts";
import { parseNumber } from "./parse-number.ts";
import type { Expander } from "./types.ts";

const UNITLESS_NUMBER = /^-?\d*\.?\d+$/;

export const lengthOrAuto: Expander = ({ prop, single }) => [
  [prop, parseLength(single(), { auto: true })],
];

export const length: Expander = ({ prop, single }) => [[prop, parseLength(single())]];

export const borderRadius: Expander = ({ prop, tokens, single }) => {
  if (tokens.length > 1) fail(PER_CORNER_RADIUS_LATER);
  return [[prop, parseLength(single(), { percent: false })]];
};

export const color: Expander = ({ prop, single }) => [[prop, parseColor(single())]];

export const number: Expander = ({ prop, single }) => [[prop, parseNumber(single())]];

export const keyword =
  (allowed: string[]): Expander =>
  ({ prop, single }) => {
    const k = single();
    return allowed.includes(k) ? [[prop, k]] : fail(unsupportedKeyword(prop, k));
  };

export const display: Expander = ({ prop, single }) => {
  const k = single();
  if (DISPLAY_VALUES.has(k)) return [[prop, k]];
  if (k === DISPLAY_LATER) return fail(DISPLAY_GRID_LATER);
  return fail(unsupportedDisplay(k));
};

export const position: Expander = ({ prop, single }) => {
  const k = single();
  const value = POSITION_VALUES.get(k);
  return value ? [[prop, value]] : fail(unsupportedPosition(k));
};

export const lineHeight: Expander = ({ prop, single }) => {
  const t = single();
  return [[prop, UNITLESS_NUMBER.test(t) ? Number(t) : parseLength(t, { percent: false })]];
};
