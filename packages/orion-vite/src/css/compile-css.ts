import { animationNames } from "./animation.ts";
import { TABLE_VERSION } from "./contract.ts";
import { type AtRule, compileKeyframes, KEYFRAMES_RULE } from "./keyframes.ts";
import {
  atRuleLater,
  EXPECTED_OPEN_BRACE,
  MISSING_CLOSE_BRACE,
  NESTED_RULES,
  unknownAnimation,
} from "./messages.ts";
import { parseRuleBody, parseSelectorList } from "./parse-block.ts";
import { sourcePosition } from "./source-position.ts";
import type {
  CompileResult,
  CompileTarget,
  CssError,
  Keyframes,
  PlacedDeclaration,
  Reporter,
  Rule,
} from "./types.ts";

const COMMENT = /\/\*[\s\S]*?\*\//g;
const NOT_NEWLINE = /[^\n]/g;
const WHITESPACE = /\s/;
const AT_RULE_NAME = /^@[\w-]+/;
const AT = "@";
const STOP = -1;

const stripComments = (source: string): string =>
  source.replace(COMMENT, (comment) => comment.replace(NOT_NEWLINE, " "));

function skipWhitespace(text: string, from: number): number {
  let i = from;
  while (i < text.length && WHITESPACE.test(text[i])) i++;
  return i;
}

function matchingBrace(text: string, open: number): number {
  let depth = 0;
  let i = open;
  for (; i < text.length; i++) {
    if (text[i] === "{") depth++;
    if (text[i] === "}" && --depth === 0) break;
  }
  return i;
}

const atRuleName = (text: string, start: number): string =>
  AT_RULE_NAME.exec(text.slice(start))?.[0] ?? AT;

interface Sheet {
  text: string;
  target: CompileTarget;
  report: Reporter;
  rules: Rule[];
  keyframes: Keyframes[];
  placed: PlacedDeclaration[];
}

function addKeyframes(sheet: Sheet, rule: AtRule): void {
  const keyframes = compileKeyframes(rule, sheet.report, sheet.target);
  if (keyframes) sheet.keyframes.push(keyframes);
}

const AT_RULES = new Map([[KEYFRAMES_RULE, addKeyframes]]);

function compileAtRule(sheet: Sheet, start: number): number {
  const { text, report } = sheet;
  const name = atRuleName(text, start);
  const compile = AT_RULES.get(name.toLowerCase());
  if (!compile) report(atRuleLater(name), start);
  const open = text.indexOf("{", start);
  if (open < 0) {
    if (compile) report(EXPECTED_OPEN_BRACE, start);
    return STOP;
  }
  const close = matchingBrace(text, open);
  if (compile && close === text.length) report(MISSING_CLOSE_BRACE, open);
  const prelude = text.slice(start + name.length, open);
  compile?.(sheet, { prelude, body: text.slice(open + 1, close), start, bodyStart: open + 1 });
  return close + 1;
}

function compileRule({ text, target, report, rules, placed }: Sheet, start: number): number {
  const open = text.indexOf("{", start);
  if (open < 0) {
    report(EXPECTED_OPEN_BRACE, start);
    return STOP;
  }
  const close = text.indexOf("}", open);
  if (close < 0) {
    report(MISSING_CLOSE_BRACE, open);
    return STOP;
  }
  const body = text.slice(open + 1, close);
  if (body.includes("{")) report(NESTED_RULES, open);
  const selectors = parseSelectorList(text.slice(start, open), start, report, target.contract);
  const own = parseRuleBody(body, open + 1, report, target);
  placed.push(...own);
  const declarations = own.map(({ declaration }) => declaration);
  for (const selector of selectors) rules.push({ selector, declarations });
  return close + 1;
}

function lintAnimationNames({ placed, keyframes, report }: Sheet): void {
  const known = new Set(keyframes.map(({ name }) => name));
  for (const { declaration, at } of placed)
    for (const name of animationNames(declaration))
      if (!known.has(name)) report(unknownAnimation(name), at);
}

export function compileCss(source: string, target: CompileTarget = {}): CompileResult {
  const errors: CssError[] = [];
  const report: Reporter = (message, offset) =>
    errors.push({ message, ...sourcePosition(source, offset) });
  const text = stripComments(source);
  const sheet: Sheet = { text, target, report, rules: [], keyframes: [], placed: [] };
  let i = skipWhitespace(text, 0);
  while (i < text.length) {
    const next = text[i] === AT ? compileAtRule(sheet, i) : compileRule(sheet, i);
    if (next === STOP) break;
    i = skipWhitespace(text, next);
  }
  lintAnimationNames(sheet);
  const { rules, keyframes } = sheet;
  const animated = keyframes.length > 0 ? { keyframes } : {};
  return { table: { version: TABLE_VERSION, rules, ...animated }, errors };
}
