import { EASE, FILL_MODES, NONE, PLAY_DIRECTIONS, PLAY_STATES } from "./contract.ts";
import { fail } from "./lint-error.ts";
import {
  animationItemArity,
  badAnimationName,
  badIterations,
  unknownEasing,
  unsupportedKeyword,
} from "./messages.ts";
import { parseFunction, splitTopLevel } from "./parse-function.ts";
import { splitValue } from "./split-value.ts";
import { isTime, listOf, parseDuration, parseEasing, parseTime } from "./timing.ts";
import type { Declaration, Expander, Value } from "./types.ts";

export const ANIMATION_NAME = "animation-name";
const NAME = /^-?[A-Za-z_][\w-]*$/;
const COUNT = /^\d*\.?\d+$/;
const INFINITE = "infinite";
const COLUMNS = {
  name: ANIMATION_NAME,
  duration: "animation-duration",
  easing: "animation-timing-function",
  delay: "animation-delay",
  iterations: "animation-iteration-count",
  direction: "animation-direction",
  fill: "animation-fill-mode",
  state: "animation-play-state",
};
type Column = keyof typeof COLUMNS;
type Item = Record<Column, Value>;

const DEFAULTS: Item = {
  name: NONE,
  duration: { ms: 0 },
  easing: { bezier: EASE },
  delay: { ms: 0 },
  iterations: 1,
  direction: "normal",
  fill: NONE,
  state: "running",
};

const isCount = (token: string): boolean => token === INFINITE || COUNT.test(token);
const count = (token: string): Value => (token === INFINITE ? token : Number(token));
const nameOf = (token: string): string =>
  NAME.test(token) ? token : fail(badAnimationName(token));

/** What a word of the shorthand can be, tried in the order CSS gives them. */
const READERS: [Column, (token: string) => boolean, (token: string) => Value][] = [
  ["duration", isTime, parseDuration],
  ["delay", isTime, parseTime],
  ["easing", (token) => parseEasing(token) !== undefined, (token) => parseEasing(token) ?? token],
  ["iterations", isCount, count],
  ["direction", (token) => PLAY_DIRECTIONS.has(token), String],
  ["fill", (token) => FILL_MODES.has(token), String],
  ["state", (token) => PLAY_STATES.has(token), String],
  ["name", (token) => NAME.test(token), nameOf],
];

function animationItem(text: string): Item {
  const read = new Map<Column, Value>();
  for (const token of splitValue(text)) {
    const fits = READERS.filter(([, is]) => is(token));
    if (fits.length === 0) fail(parseFunction(token) ? unknownEasing(token) : badIterations(token));
    const free = fits.find(([column]) => !read.has(column));
    if (!free) return fail(animationItemArity(text));
    const [column, , parse] = free;
    read.set(column, parse(token));
  }
  return { ...DEFAULTS, ...Object.fromEntries(read) };
}

export const animation: Expander = ({ tokens }) => {
  const items = splitTopLevel(tokens.join(" ")).map(animationItem);
  return Object.entries(COLUMNS).map(([column, prop]): Declaration => {
    const values = items.map((item) => item[column as Column]);
    return [prop, { list: values }];
  });
};

export const animationName = listOf(nameOf);

export const animationIterationCount = listOf((token) =>
  isCount(token) ? count(token) : fail(badIterations(token)),
);

export const keywordList =
  (allowed: ReadonlySet<string>): Expander =>
  (value) =>
    listOf((token) => (allowed.has(token) ? token : fail(unsupportedKeyword(value.prop, token))))(
      value,
    );

export function animationNames([prop, value]: Declaration): string[] {
  if (prop !== ANIMATION_NAME || typeof value !== "object" || !("list" in value)) return [];
  return value.list.filter((name) => typeof name === "string" && name !== NONE) as string[];
}
