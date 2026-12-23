import { type Length, length } from "./length.ts";

type Move = { translate: Length[] };
export type TransformStep = Move | { call: [name: string, ...args: number[]] };
export type TransformValue = TransformStep | { list: TransformStep[] };

interface TransformFunction {
  most: number;
  read(args: string[]): TransformStep | undefined;
}

const NONE = "none";
const LIST = /^(?:\w+\([^()]+\)\s*)+$/;
const FUNCTION = /(\w+)\(([^()]+)\)/g;
const ANGLE = /^([-+]?(?:\d+\.?\d*|\.\d+)(?:e[-+]?\d+)?)(deg|grad|rad|turn)$/;
const DEGREES: Record<string, number> = { deg: 1, grad: 0.9, rad: 180 / Math.PI, turn: 360 };
const PERCENT = 100;
const ZERO: Length = { px: 0 };
const UNCHANGED = 1;

function move(...axes: (Length | undefined)[]): Move | undefined {
  const known = axes.filter((axis) => axis !== undefined);
  return known.length === axes.length ? { translate: known } : undefined;
}

function call(name: string, ...args: number[]): TransformStep | undefined {
  return args.every(Number.isFinite) ? { call: [name, ...args] } : undefined;
}

const factor = (text: string): number =>
  text.endsWith("%") ? Number(text.slice(0, -1)) / PERCENT : Number(text);

function degrees(text: string): number {
  const [, amount, unit = ""] = ANGLE.exec(text) ?? [];
  return Number(text) === 0 ? 0 : Number(amount) * (DEGREES[unit] ?? Number.NaN);
}

const FUNCTIONS: Record<string, TransformFunction> = {
  translate: { most: 2, read: ([x = "", y = "0"]) => move(length(x), length(y)) },
  translateX: { most: 1, read: ([x = ""]) => move(length(x), ZERO) },
  translateY: { most: 1, read: ([y = ""]) => move(ZERO, length(y)) },
  scale: { most: 2, read: ([x = "", y = x]) => call("scale", factor(x), factor(y)) },
  scaleX: { most: 1, read: ([x = ""]) => call("scale", factor(x), UNCHANGED) },
  scaleY: { most: 1, read: ([y = ""]) => call("scale", UNCHANGED, factor(y)) },
  rotate: { most: 1, read: ([angle = ""]) => call("rotate", degrees(angle)) },
};

function step(name: string, body: string): TransformStep | undefined {
  const args = body.split(",").map((part) => part.trim());
  const known = Object.hasOwn(FUNCTIONS, name) ? FUNCTIONS[name] : undefined;
  return known && args.length <= known.most && !args.includes("") ? known.read(args) : undefined;
}

export function transform(value: string | number): TransformValue | undefined {
  const text = String(value);
  if (text === NONE) return { translate: [ZERO, ZERO] };
  if (!LIST.test(text)) return undefined;
  const found = [...text.matchAll(FUNCTION)].map(([, name = "", body = ""]) => step(name, body));
  const steps = found.filter((one) => one !== undefined);
  if (steps.length < found.length) return undefined;
  const [first] = steps;
  return steps.length === 1 && first && "translate" in first ? first : { list: steps };
}

const CENTRE = "center";
const PLACES: Record<string, Length> = {
  left: { pct: 0 },
  top: { pct: 0 },
  [CENTRE]: { pct: 50 },
  right: { pct: 100 },
  bottom: { pct: 100 },
};
const HORIZONTAL = new Set(["left", "right"]);
const VERTICAL = new Set(["top", "bottom"]);

export function transformOrigin(value: string | number): { list: Length[] } | undefined {
  const parts = typeof value === "number" ? [value] : value.split(/\s+/);
  const [first = "", second = CENTRE] = parts;
  const swapped = VERTICAL.has(String(first)) || HORIZONTAL.has(String(second));
  const [x, y] = swapped ? [second, first] : [first, second];
  const words = [x, y].every((part) => Object.hasOwn(PLACES, part));
  if (parts.length > 2 || VERTICAL.has(String(x)) || HORIZONTAL.has(String(y))) return undefined;
  if (first === "" || (swapped && !words)) return undefined;
  const [across, down] = [x, y].map((part) => PLACES[part] ?? length(part));
  return across && down ? { list: [across, down] } : undefined;
}
