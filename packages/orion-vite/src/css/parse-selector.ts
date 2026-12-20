import { fail } from "./lint-error.ts";
import {
  ATTRIBUTE_SELECTORS_LATER,
  EMPTY_SELECTOR,
  HAS_UNSUPPORTED,
  PSEUDO_ELEMENTS,
  SELECTOR_ENDS_WITH_CHILD,
  SELECTOR_STARTS_WITH_CHILD,
  SIBLING_COMBINATORS,
} from "./messages.ts";
import { CONTRACT_VERSION } from "./contract.ts";
import { parseCompound } from "./parse-compound.ts";
import type { Compound } from "./types.ts";

const CHILD = ">";
const CHILD_SPACING = /\s*>\s*/g;
const WHITESPACE = /\s+/;

const UNSUPPORTED_SYNTAX: [(selector: string) => boolean, string][] = [
  [(s) => /[+~]/.test(s), SIBLING_COMBINATORS],
  [(s) => s.includes("::"), PSEUDO_ELEMENTS],
  [(s) => s.includes("["), ATTRIBUTE_SELECTORS_LATER],
  [(s) => s.includes(":has("), HAS_UNSUPPORTED],
];

function checkSyntax(selector: string): void {
  if (!selector) fail(EMPTY_SELECTOR);
  for (const [matches, message] of UNSUPPORTED_SYNTAX) {
    if (matches(selector)) fail(message);
  }
}

export function parseSelector(text: string, contract = CONTRACT_VERSION): Compound[] {
  const selector = text.trim();
  checkSyntax(selector);
  const parts = selector.replace(CHILD_SPACING, ` ${CHILD} `).split(WHITESPACE);
  const out: Compound[] = [];
  let combinator: Compound["combinator"] = "descendant";
  for (const part of parts) {
    if (part === CHILD) {
      if (out.length === 0) fail(SELECTOR_STARTS_WITH_CHILD);
      combinator = "child";
      continue;
    }
    const compound = parseCompound(part, contract);
    if (out.length > 0 && combinator === "child") compound.combinator = "child";
    out.push(compound);
    combinator = "descendant";
  }
  if (combinator === "child") fail(SELECTOR_ENDS_WITH_CHILD);
  return out;
}
