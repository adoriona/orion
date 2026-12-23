import { fail } from "./lint-error.ts";
import {
  AUTO_REPEAT_FIXED,
  badGridFlow,
  badGridLine,
  badRepeatCount,
  gridAreaArity,
  gridLineArity,
  NAMED_LINES_LATER,
  NEGATIVE_LENGTH,
  ONE_AUTO_REPEAT,
  TRACK_LIST_EMPTY,
  trackArity,
  unknownTrack,
} from "./messages.ts";
import { parseFunction, splitTopLevel } from "./parse-function.ts";
import { parseLength } from "./parse-length.ts";
import { splitValue } from "./split-value.ts";
import type { Declaration, Expander, Value } from "./types.ts";

const AUTO = "auto";
const FLEXIBLE = /^(\d*\.?\d+)fr$/;
const INTEGER = /^[-+]?\d+$/;
const SPAN = /^span\s+(\d+)$/;
const NAMED_LINE = /^\[/;
const SIZE_KEYWORDS = new Set([AUTO, "min-content", "max-content"]);
const AUTO_REPEATS = new Set(["auto-fill", "auto-fit"]);
const MAX_LINE = 10_000;
const FLOWS = new Map([
  ["row", "row"],
  ["column", "column"],
  ["dense", "row dense"],
  ["row dense", "row dense"],
  ["dense row", "row dense"],
  ["column dense", "column dense"],
  ["dense column", "column dense"],
]);

const call = (name: string, ...args: Value[]): Value => ({ call: [name, ...args] });

function fixedSize(token: string): Value {
  const length = parseLength(token);
  const negative = typeof length === "object" && (Object.values(length)[0] as number) < 0;
  return negative ? fail(NEGATIVE_LENGTH(token)) : length;
}

function breadth(token: string, flexible = true): Value {
  if (SIZE_KEYWORDS.has(token)) return token;
  if (NAMED_LINE.test(token)) return fail(NAMED_LINES_LATER);
  const fraction = FLEXIBLE.exec(token)?.[1];
  if (fraction === undefined) return fixedSize(token);
  return flexible ? { fr: Number(fraction) } : fail(unknownTrack(token));
}

const TRACK_FUNCTIONS = new Map<string, [arity: number, build: (args: string[]) => Value]>([
  ["minmax", [2, ([min, max]) => call("minmax", breadth(min, false), breadth(max))]],
  ["fit-content", [1, ([limit]) => call("fit-content", fixedSize(limit))]],
]);

function track(token: string): Value {
  const used = parseFunction(token);
  if (!used) return breadth(token);
  const [arity, build] = TRACK_FUNCTIONS.get(used.name) ?? fail(unknownTrack(token));
  const args = splitTopLevel(used.body);
  return args.length === arity ? build(args) : fail(trackArity(token, arity));
}

const isSize = (value: Value): boolean =>
  typeof value === "object" && ("px" in value || "pct" in value || "em" in value);

/** What the browser can count: `auto-fill` needs to know how wide each track is. */
function isFixed(value: Value): boolean {
  if (typeof value !== "object" || !("call" in value)) return isSize(value);
  const [name, ...args] = value.call;
  return name === "minmax" && args.some(isSize);
}

function repeatCount(token: string): Value {
  if (AUTO_REPEATS.has(token)) return token;
  const count = Number(token);
  return INTEGER.test(token) && count > 0 && count <= MAX_LINE
    ? count
    : fail(badRepeatCount(token));
}

function component(token: string): Value {
  const used = parseFunction(token);
  if (used?.name !== "repeat") return track(token);
  const [count, tracks = "", ...rest] = splitTopLevel(used.body);
  const list = splitValue(tracks).map(track);
  if (list.length === 0 || rest.length > 0) return fail(trackArity(token, 2));
  return call("repeat", repeatCount(count), { list });
}

function repeatedTracks(value: Value): { auto: boolean; tracks: Value[] } {
  if (typeof value !== "object" || !("call" in value) || value.call[0] !== "repeat")
    return { auto: false, tracks: [value] };
  const [, count, tracks] = value.call;
  return { auto: typeof count === "string", tracks: (tracks as { list: Value[] }).list };
}

export const gridTemplate: Expander = ({ prop, tokens }) => {
  if (tokens.length === 0) return fail(TRACK_LIST_EMPTY(prop));
  if (tokens.length === 1 && tokens[0] === "none") return [[prop, { list: [] }]];
  const list = tokens.map(component);
  const parts = list.map(repeatedTracks);
  const automatic = parts.filter((part) => part.auto).length;
  if (automatic > 1) fail(ONE_AUTO_REPEAT);
  if (automatic && !parts.every((part) => part.tracks.every(isFixed))) fail(AUTO_REPEAT_FIXED);
  return [[prop, { list }]];
};

export const gridAuto: Expander = ({ prop, tokens }) =>
  tokens.length > 0 ? [[prop, { list: tokens.map(track) }]] : fail(TRACK_LIST_EMPTY(prop));

export const gridAutoFlow: Expander = ({ prop, tokens }) => {
  const flow = FLOWS.get(tokens.join(" "));
  return [[prop, flow ?? fail(badGridFlow(tokens.join(" ")))]];
};

function line(text: string): Value {
  if (text === AUTO) return AUTO;
  const span = Number(SPAN.exec(text)?.[1] ?? 0);
  if (span > 0 && span <= MAX_LINE) return call("span", span);
  const index = Number(text);
  const valid = INTEGER.test(text) && index !== 0 && Math.abs(index) <= MAX_LINE;
  return valid ? index : fail(badGridLine(text));
}

const slashed = (tokens: string[]): string[] => splitTopLevel(tokens.join(" "), "/");

export const gridLine: Expander = ({ prop, tokens }) => [[prop, line(tokens.join(" "))]];

export const gridAxis: Expander = ({ prop, tokens }) => {
  const [start, end = AUTO, ...rest] = slashed(tokens);
  if (rest.length > 0) fail(gridLineArity(prop));
  return [
    [`${prop}-start`, line(start)],
    [`${prop}-end`, line(end)],
  ];
};

const AREA_SIDES = ["grid-row-start", "grid-column-start", "grid-row-end", "grid-column-end"];

export const gridArea: Expander = ({ tokens }) => {
  const parts = slashed(tokens);
  if (parts.length > AREA_SIDES.length) fail(gridAreaArity);
  return AREA_SIDES.map((side, i): Declaration => [side, line(parts[i] ?? AUTO)]);
};
