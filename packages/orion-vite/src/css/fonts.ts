import { fail } from "./lint-error.ts";
import {
  badFamilyList,
  fontWeightRange,
  RELATIVE_WEIGHT,
  unknownFamily,
  weightWithoutFile,
} from "./messages.ts";
import { parseNumber } from "./parse-number.ts";
import type { Declaration, Expander, LintFont, Reporter } from "./types.ts";

const FAMILY = "font-family";
const WEIGHT = "font-weight";
const NAMED_WEIGHTS = new Map([
  ["normal", 400],
  ["bold", 700],
]);
const RELATIVE_WEIGHTS = new Set(["bolder", "lighter"]);
const MAX_WEIGHT = 1000;
const FAMILY_NAME = /^(?:"([^"]+)"|'([^']+)'|([A-Za-z_][\w-]*(?: [\w-]+)*))$/;
const FAMILY_SEPARATOR = /,(?=(?:[^"]*"[^"]*")*[^"]*$)(?=(?:[^']*'[^']*')*[^']*$)/;

export interface PlacedDeclaration {
  declaration: Declaration;
  at: number;
}

export const fontFamily: Expander = ({ prop, tokens }) => {
  const text = tokens.join(" ");
  const names = text.split(FAMILY_SEPARATOR).map((part) => {
    const match = FAMILY_NAME.exec(part.trim());
    return match ? (match[1] ?? match[2] ?? match[3]) : fail(badFamilyList(text));
  });
  return [[prop, { list: names }]];
};

export const fontWeight: Expander = ({ prop, single }) => {
  const token = single();
  if (RELATIVE_WEIGHTS.has(token)) fail(RELATIVE_WEIGHT);
  const weight = NAMED_WEIGHTS.get(token) ?? parseNumber(token);
  if (weight < 1 || weight > MAX_WEIGHT) fail(fontWeightRange(token));
  return [[prop, weight]];
};

const same = (a: string, b: string): boolean => a.toLowerCase() === b.toLowerCase();

function familiesOf([prop, value]: Declaration): string[] {
  if (prop !== FAMILY || typeof value !== "object" || !("list" in value)) return [];
  return value.list.filter((name) => typeof name === "string");
}

/** A name or a weight that no font of the bundle has, checked rule by rule. */
export function lintFonts(
  placed: readonly PlacedDeclaration[],
  fonts: readonly LintFont[],
  report: Reporter,
): void {
  let family: string | undefined;
  for (const { declaration, at } of placed) {
    const names = familiesOf(declaration);
    family = names[0] ?? family;
    const unknown = names.find((name) => !fonts.some((font) => same(font.family, name)));
    if (unknown) report(unknownFamily(unknown, [...new Set(fonts.map((f) => f.family))]), at);
  }
  const own = fonts.filter((font) => family !== undefined && same(font.family, family));
  const candidates = own.length > 0 ? own : fonts;
  const weights = [...new Set(candidates.map((font) => font.weight))].toSorted((a, b) => a - b);
  for (const { declaration, at } of placed) {
    const [prop, weight] = declaration;
    if (prop !== WEIGHT || weights.includes(weight as number)) continue;
    report(weightWithoutFile(String(weight), weights, own[0]?.family), at);
  }
}
