import { EASINGS } from "./contract.ts";
import { fail } from "./lint-error.ts";
import { bezierArity, NEGATIVE_DURATION, notATime, unknownEasing } from "./messages.ts";
import { parseFunction, splitTopLevel } from "./parse-function.ts";
import { parseNumber } from "./parse-number.ts";
import type { Expander, Value } from "./types.ts";

const TIME = /^(-?\d*\.?\d+)(ms|s)$/;
const MS_PER_UNIT = new Map([
  ["ms", 1],
  ["s", 1000],
]);
const CUBIC_BEZIER = "cubic-bezier";
const BEZIER_POINTS = 4;

export const isTime = (token: string): boolean => TIME.test(token);

export function parseTime(token: string): Value {
  const match = TIME.exec(token);
  if (!match) return fail(notATime(token));
  const [, number, unit] = match;
  return { ms: Number(number) * (MS_PER_UNIT.get(unit) ?? 1) };
}

export function parseDuration(token: string): Value {
  const time = parseTime(token) as { ms: number };
  return time.ms < 0 ? fail(NEGATIVE_DURATION) : time;
}

export function parseEasing(token: string): Value | undefined {
  const keyword = EASINGS.get(token);
  if (keyword) return { bezier: keyword };
  const call = parseFunction(token);
  if (call?.name !== CUBIC_BEZIER) return undefined;
  const points = splitTopLevel(call.body).map(parseNumber);
  if (points.length !== BEZIER_POINTS) fail(bezierArity(token));
  return { bezier: points };
}

const easing = (token: string): Value => parseEasing(token) ?? fail(unknownEasing(token));

/** A longhand that takes a list, each item read on its own. */
export const listOf =
  (parse: (item: string) => Value): Expander =>
  ({ prop, tokens }) => [[prop, { list: splitTopLevel(tokens.join(" ")).map(parse) }]];

export const durations = listOf(parseDuration);
export const delays = listOf(parseTime);
export const easings = listOf(easing);
