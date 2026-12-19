import { fail } from "./lint-error.ts";
import { AUTO_NOT_VALID, later, notALength, PERCENT_NOT_VALID, physicalUnit } from "./messages.ts";
import type { LengthOptions, Value } from "./types.ts";

const AUTO = "auto";
const ROOT_FONT_SIZE_PX = 16;
const LENGTH = /^(-?\d*\.?\d+)(px|%|em|rem|vw|vh|cm|mm|in|pt|pc)$/;

type UnitParser = (n: number, opts: LengthOptions, unit: string) => Value;

const viewportUnit: UnitParser = (_n, _opts, unit) => fail(later(unit));

const UNITS = new Map<string, UnitParser>([
  ["px", (n) => ({ px: n })],
  ["rem", (n) => ({ px: n * ROOT_FONT_SIZE_PX })],
  ["em", (n) => ({ em: n })],
  ["%", (n, opts) => (opts.percent === false ? fail(PERCENT_NOT_VALID) : { pct: n })],
  ["vw", viewportUnit],
  ["vh", viewportUnit],
]);

const physical: UnitParser = (_n, _opts, unit) => fail(physicalUnit(unit));

export function parseLength(token: string, opts: LengthOptions = {}): Value {
  if (token === AUTO) return opts.auto ? AUTO : fail(AUTO_NOT_VALID);
  if (token === "0") return { px: 0 };
  const match = LENGTH.exec(token);
  if (!match) return fail(notALength(token));
  const [, number, unit] = match;
  return (UNITS.get(unit) ?? physical)(Number(number), opts, unit);
}
