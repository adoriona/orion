import { ANIMATABLE, CONTRACT_VERSION, KEYFRAMES_SINCE, NONE } from "./contract.ts";
import { catchLintError, fail } from "./lint-error.ts";
import {
  badKeyframe,
  badKeyframesName,
  EXPECTED_OPEN_BRACE,
  MISSING_CLOSE_BRACE,
  newerContract,
  notAnimated,
  takesOneValue,
} from "./messages.ts";
import { parseDeclarations } from "./parse-block.ts";
import type {
  CompileTarget,
  Declaration,
  Keyframe,
  Keyframes,
  PlacedDeclaration,
  Reporter,
  Value,
} from "./types.ts";

export const KEYFRAMES_RULE = "@keyframes";
const EASING = "animation-timing-function";
const NAME = /^-?[A-Za-z_][\w-]*$/;
const PERCENT = /^(\d*\.?\d+)%$/;
const PERCENT_SCALE = 100;
const EDGES = new Map([
  ["from", 0],
  ["to", 1],
]);

export interface AtRule {
  /** Between the name of the rule and its brace. */
  prelude: string;
  body: string;
  start: number;
  bodyStart: number;
}

function offsetOf(selector: string): number {
  const edge = EDGES.get(selector.toLowerCase());
  if (edge !== undefined) return edge;
  const percent = Number(PERCENT.exec(selector)?.[1] ?? Number.NaN);
  return percent <= PERCENT_SCALE ? percent / PERCENT_SCALE : fail(badKeyframe(selector));
}

const onlyItem = (value: Value): Value | undefined =>
  typeof value === "object" && "list" in value && value.list.length === 1
    ? value.list[0]
    : undefined;

function readBlock(placed: PlacedDeclaration[], report: Reporter): Omit<Keyframe, "offset"> {
  const declarations: Declaration[] = [];
  let easing: Value | undefined;
  for (const { declaration, at } of placed) {
    const [prop, value] = declaration;
    if (prop === EASING) {
      easing = onlyItem(value);
      if (!easing) report(takesOneValue(prop), at);
    } else if (ANIMATABLE.includes(prop)) declarations.push(declaration);
    else report(notAnimated(prop), at);
  }
  return easing ? { easing, declarations } : { declarations };
}

/** Frames with the same offset are one, with the later declarations on top. */
function add(frames: Map<number, Keyframe>, offset: number, block: Omit<Keyframe, "offset">): void {
  const known = frames.get(offset);
  const declarations = [...(known?.declarations ?? []), ...block.declarations];
  frames.set(offset, { ...known, ...block, offset, declarations });
}

function readFrames(rule: AtRule, report: Reporter, target: CompileTarget): Keyframe[] {
  const frames = new Map<number, Keyframe>();
  let i = 0;
  while (rule.body.slice(i).trim()) {
    const at = rule.bodyStart + i + rule.body.slice(i).search(/\S/);
    const open = rule.body.indexOf("{", i);
    const close = rule.body.indexOf("}", open);
    if (open < 0 || close < 0) {
      report(open < 0 ? EXPECTED_OPEN_BRACE : MISSING_CLOSE_BRACE, at);
      break;
    }
    const text = rule.body.slice(open + 1, close);
    const placed = parseDeclarations(text, rule.bodyStart + open + 1, report, target.contract);
    const block = readBlock(placed, report);
    for (const selector of rule.body.slice(i, open).split(","))
      catchLintError(
        () => add(frames, offsetOf(selector.trim()), block),
        (message) => report(message, at),
      );
    i = close + 1;
  }
  return [...frames.values()].toSorted((a, b) => a.offset - b.offset);
}

export function compileKeyframes(
  rule: AtRule,
  report: Reporter,
  target: CompileTarget,
): Keyframes | undefined {
  const contract = target.contract ?? CONTRACT_VERSION;
  const name = rule.prelude.trim();
  if (contract < KEYFRAMES_SINCE)
    report(newerContract(KEYFRAMES_RULE, KEYFRAMES_SINCE, contract), rule.start);
  else if (!NAME.test(name) || name === NONE) report(badKeyframesName(name), rule.start);
  else return { name, frames: readFrames(rule, report, target) };
  return undefined;
}
