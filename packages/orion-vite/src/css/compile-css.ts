import { TABLE_VERSION } from "./contract.ts";
import { atRuleLater, EXPECTED_OPEN_BRACE, MISSING_CLOSE_BRACE, NESTED_RULES } from "./messages.ts";
import { parseDeclarationList, parseSelectorList } from "./parse-block.ts";
import { sourcePosition } from "./source-position.ts";
import type { CompileResult, CompileTarget, CssError, Reporter, Rule } from "./types.ts";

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

function skipAtRule(text: string, start: number, report: Reporter): number {
  report(atRuleLater(AT_RULE_NAME.exec(text.slice(start))?.[0] ?? AT), start);
  const open = text.indexOf("{", start);
  return open < 0 ? STOP : matchingBrace(text, open) + 1;
}

function compileRule(
  text: string,
  start: number,
  rules: Rule[],
  report: Reporter,
  target: CompileTarget,
): number {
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
  const declarations = parseDeclarationList(body, open + 1, report, target);
  for (const selector of selectors) rules.push({ selector, declarations });
  return close + 1;
}

export function compileCss(source: string, target: CompileTarget = {}): CompileResult {
  const text = stripComments(source);
  const rules: Rule[] = [];
  const errors: CssError[] = [];
  const report: Reporter = (message, offset) =>
    errors.push({ message, ...sourcePosition(source, offset) });
  let i = skipWhitespace(text, 0);
  while (i < text.length) {
    const next =
      text[i] === AT ? skipAtRule(text, i, report) : compileRule(text, i, rules, report, target);
    if (next === STOP) break;
    i = skipWhitespace(text, next);
  }
  return { table: { version: TABLE_VERSION, rules }, errors };
}
