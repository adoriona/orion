import { expandDeclaration } from "./expand-declaration.ts";
import { lintFonts } from "./fonts.ts";
import { catchLintError } from "./lint-error.ts";
import { expectedDeclaration } from "./messages.ts";
import { splitOutside } from "./parse-function.ts";
import { parseSelector } from "./parse-selector.ts";
import type { CompileTarget, Compound, Declaration, PlacedDeclaration, Reporter } from "./types.ts";

const leadingSpace = (text: string): number => text.length - text.trimStart().length;

export function parseSelectorList(
  text: string,
  offset: number,
  report: Reporter,
  contract?: number,
): Compound[][] {
  const selectors: Compound[][] = [];
  let at = offset;
  for (const part of text.split(",")) {
    const start = at + leadingSpace(part);
    catchLintError(
      () => selectors.push(parseSelector(part, contract)),
      (message) => report(message, start),
    );
    at += part.length + 1;
  }
  return selectors;
}

function parseDeclaration(
  chunk: string,
  at: number,
  report: Reporter,
  contract?: number,
): Declaration[] {
  const colon = chunk.indexOf(":");
  if (colon < 0) {
    report(expectedDeclaration(chunk.trim()), at);
    return [];
  }
  const prop = chunk.slice(0, colon).trim().toLowerCase();
  let declarations: Declaration[] = [];
  catchLintError(
    () => (declarations = expandDeclaration(prop, chunk.slice(colon + 1), contract)),
    (message) => report(message, at),
  );
  return declarations;
}

export function parseDeclarations(
  text: string,
  offset: number,
  report: Reporter,
  contract?: number,
): PlacedDeclaration[] {
  const placed: PlacedDeclaration[] = [];
  let at = offset;
  for (const chunk of splitOutside(text, ";")) {
    const start = at + leadingSpace(chunk);
    at += chunk.length + 1;
    if (!chunk.trim()) continue;
    for (const declaration of parseDeclaration(chunk, start, report, contract))
      placed.push({ declaration, at: start });
  }
  return placed;
}

export function parseRuleBody(
  text: string,
  offset: number,
  report: Reporter,
  { contract, fonts }: CompileTarget,
): PlacedDeclaration[] {
  const placed = parseDeclarations(text, offset, report, contract);
  if (fonts) lintFonts(placed, fonts, report);
  return placed;
}
