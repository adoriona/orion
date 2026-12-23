import { NONE, TRANSFORMS_UNSUPPORTED } from "./contract.ts";
import { fail } from "./lint-error.ts";
import {
  flatTransform,
  notAnAngle,
  ORIGIN_ARITY,
  originAxes,
  transformArity,
  unknownTransform,
} from "./messages.ts";
import { parseFunction, splitTopLevel } from "./parse-function.ts";
import { parseLength } from "./parse-length.ts";
import { parseNumber } from "./parse-number.ts";
import type { Expander, Value } from "./types.ts";

type Step = { translate: [Value, Value] } | { call: [name: string, ...args: Value[]] };

interface TransformFunction {
  most: number;
  read(args: string[]): Step;
}

const ANGLE = /^(-?\d*\.?\d+)(deg|grad|rad|turn)$/;
const DEGREES = new Map([
  ["deg", 1],
  ["grad", 0.9],
  ["rad", 180 / Math.PI],
  ["turn", 360],
]);
const ZERO: Value = { px: 0 };
const UNCHANGED = 1;

function degrees(token: string): number {
  if (Number(token) === 0) return 0;
  const match = ANGLE.exec(token);
  return match ? Number(match[1]) * (DEGREES.get(match[2]) ?? 1) : fail(notAnAngle(token));
}

const move = (x: Value, y: Value): Step => ({ translate: [x, y] });
const scale = (x: number, y: number): Step => ({ call: ["scale", x, y] });

const FUNCTIONS = new Map<string, TransformFunction>([
  [
    "translate",
    { most: 2, read: ([x, y]) => move(parseLength(x), y === undefined ? ZERO : parseLength(y)) },
  ],
  ["translateX", { most: 1, read: ([x]) => move(parseLength(x), ZERO) }],
  ["translateY", { most: 1, read: ([y]) => move(ZERO, parseLength(y)) }],
  ["scale", { most: 2, read: ([x, y = x]) => scale(parseNumber(x), parseNumber(y)) }],
  ["scaleX", { most: 1, read: ([x]) => scale(parseNumber(x), UNCHANGED) }],
  ["scaleY", { most: 1, read: ([y]) => scale(UNCHANGED, parseNumber(y)) }],
  ["rotate", { most: 1, read: ([angle]) => ({ call: ["rotate", degrees(angle)] }) }],
]);

function step(token: string): Step {
  const call = parseFunction(token);
  if (!call) return fail(unknownTransform(token));
  if (TRANSFORMS_UNSUPPORTED.has(call.name)) fail(flatTransform(call.name));
  const known = FUNCTIONS.get(call.name);
  if (!known) return fail(unknownTransform(call.name));
  const args = splitTopLevel(call.body);
  if (args.length > known.most || args.includes("")) fail(transformArity(token, known.most));
  return known.read(args);
}

/** A lone translate() keeps the shape it had before there were lists. */
export const transform: Expander = ({ prop, tokens }) => {
  if (tokens.length === 1 && tokens[0] === NONE) return [[prop, move(ZERO, ZERO)]];
  const steps = tokens.map(step);
  const [first] = steps;
  return [[prop, steps.length === 1 && "translate" in first ? first : { list: steps }]];
};

const CENTRE: Value = { pct: 50 };
const ORIGIN_X = new Map<string, Value>([
  ["left", { pct: 0 }],
  ["right", { pct: 100 }],
]);
const ORIGIN_Y = new Map<string, Value>([
  ["top", { pct: 0 }],
  ["bottom", { pct: 100 }],
]);
const ORIGIN_CENTRE = "center";

const originPart = (token: string): Value =>
  token === ORIGIN_CENTRE
    ? CENTRE
    : (ORIGIN_X.get(token) ?? ORIGIN_Y.get(token) ?? parseLength(token));

export const transformOrigin: Expander = ({ prop, tokens }) => {
  if (tokens.length === 0 || tokens.length > 2) fail(ORIGIN_ARITY);
  const [first, second = ORIGIN_CENTRE] = tokens;
  const swapped = ORIGIN_Y.has(first) || ORIGIN_X.has(second);
  const [x, y] = swapped ? [second, first] : [first, second];
  const named = [x, y].every((token) => !Number.isFinite(Number.parseFloat(token)));
  if (ORIGIN_Y.has(x) || ORIGIN_X.has(y) || (swapped && !named)) fail(originAxes(tokens.join(" ")));
  return [[prop, { list: [originPart(x), originPart(y)] }]];
};
