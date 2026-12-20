import { ALL_PROPERTIES, ANIMATABLE, EASE, EASINGS, NONE, TRANSFORMS_LATER } from "./contract.ts";
import { fail } from "./lint-error.ts";
import {
  bezierArity,
  later,
  notATime,
  NEGATIVE_DURATION,
  ONE_TRANSFORM,
  transitionItemArity,
  unknownEasing,
  unknownTransform,
  unsupportedTransition,
} from "./messages.ts";
import { parseLength } from "./parse-length.ts";
import { parseNumber } from "./parse-number.ts";
import { splitValue } from "./split-value.ts";
import type { Declaration, Expander, Value } from "./types.ts";

const TIME = /^(-?\d*\.?\d+)(ms|s)$/;
const MS_PER_UNIT = new Map([
  ["ms", 1],
  ["s", 1000],
]);
const FUNCTION = /^([a-zA-Z-]+)\((.*)\)$/;
const CUBIC_BEZIER = "cubic-bezier";
const BEZIER_POINTS = 4;
const LONGHANDS = {
  property: "transition-property",
  duration: "transition-duration",
  easing: "transition-timing-function",
  delay: "transition-delay",
};
const TRANSLATE_AXES = new Map<string, (args: Value[]) => [Value, Value]>([
  ["translate", ([x, y = { px: 0 }]) => [x, y]],
  ["translateX", ([x]) => [x, { px: 0 }]],
  ["translateY", ([y]) => [{ px: 0 }, y]],
]);
const TRANSLATE_ARITY = new Map([
  ["translate", [1, 2]],
  ["translateX", [1, 1]],
  ["translateY", [1, 1]],
]);

const commaList = (value: string): string[] => {
  const out: string[] = [];
  let depth = 0;
  let current = "";
  for (const ch of value) {
    if (ch === "(") depth++;
    if (ch === ")") depth--;
    if (ch === "," && depth === 0) {
      out.push(current.trim());
      current = "";
    } else current += ch;
  }
  out.push(current.trim());
  return out;
};

const isTime = (token: string): boolean => TIME.test(token);

function parseTime(token: string): Value {
  const match = TIME.exec(token);
  if (!match) return fail(notATime(token));
  const [, number, unit] = match;
  return { ms: Number(number) * (MS_PER_UNIT.get(unit) ?? 1) };
}

function parseDuration(token: string): Value {
  const time = parseTime(token) as { ms: number };
  return time.ms < 0 ? fail(NEGATIVE_DURATION) : time;
}

function parseEasing(token: string): Value | undefined {
  const keyword = EASINGS.get(token);
  if (keyword) return { bezier: keyword };
  const match = FUNCTION.exec(token);
  if (!match || match[1] !== CUBIC_BEZIER) return undefined;
  const points = commaList(match[2]).map(parseNumber);
  if (points.length !== BEZIER_POINTS) fail(bezierArity(token));
  return { bezier: points };
}

function parseProperty(token: string): string {
  if (token === ALL_PROPERTIES || ANIMATABLE.includes(token)) return token;
  return fail(unsupportedTransition(token));
}

const list = (items: Value[]): Value => ({ list: items });

export const transitionProperty: Expander = ({ prop, tokens }) => {
  const raw = tokens.join(" ");
  if (raw === NONE) return [[prop, list([])]];
  return [[prop, list(commaList(raw).map(parseProperty))]];
};

export const transitionDuration: Expander = ({ prop, tokens }) => [
  [prop, list(commaList(tokens.join(" ")).map(parseDuration))],
];

export const transitionDelay: Expander = ({ prop, tokens }) => [
  [prop, list(commaList(tokens.join(" ")).map(parseTime))],
];

export const transitionTimingFunction: Expander = ({ prop, tokens }) => [
  [prop, list(commaList(tokens.join(" ")).map((t) => parseEasing(t) ?? fail(unknownEasing(t))))],
];

interface TransitionItem {
  property: Value;
  duration: Value;
  easing: Value;
  delay: Value;
}

const ITEM_DEFAULTS = (): TransitionItem => ({
  property: ALL_PROPERTIES,
  duration: { ms: 0 },
  easing: { bezier: EASE },
  delay: { ms: 0 },
});

function transitionItem(item: string): TransitionItem {
  const out = ITEM_DEFAULTS();
  let times = 0;
  for (const token of splitValue(item)) {
    const easing = parseEasing(token);
    if (easing) out.easing = easing;
    else if (isTime(token)) {
      if (times === 0) out.duration = parseDuration(token);
      else if (times === 1) out.delay = parseTime(token);
      else fail(transitionItemArity(item));
      times++;
    } else out.property = parseProperty(token);
  }
  return out;
}

export const transition: Expander = ({ tokens }) => {
  const raw = tokens.join(" ");
  const none = raw === NONE;
  const items = none ? [ITEM_DEFAULTS()] : commaList(raw).map(transitionItem);
  const column = (key: keyof TransitionItem): Value => list(items.map((item) => item[key]));
  return [
    [LONGHANDS.property, none ? list([]) : column("property")],
    [LONGHANDS.duration, column("duration")],
    [LONGHANDS.easing, column("easing")],
    [LONGHANDS.delay, column("delay")],
  ];
};

export const transform: Expander = ({ prop, tokens }) => {
  if (tokens.length === 1 && tokens[0] === NONE) {
    return [[prop, { translate: [{ px: 0 }, { px: 0 }] }]];
  }
  if (tokens.length !== 1) fail(ONE_TRANSFORM);
  const match = FUNCTION.exec(tokens[0]);
  if (!match) return fail(unknownTransform(tokens[0]));
  const [, name, body] = match;
  const axes = TRANSLATE_AXES.get(name);
  if (!axes)
    return TRANSFORMS_LATER.has(name) ? fail(later(`${name}()`)) : fail(unknownTransform(name));
  const args = commaList(body).map((arg) => parseLength(arg));
  const [min, max] = TRANSLATE_ARITY.get(name) ?? [1, 1];
  if (args.length < min || args.length > max) fail(unknownTransform(tokens[0]));
  const declaration: Declaration = [prop, { translate: axes(args) }];
  return [declaration];
};
