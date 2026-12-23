const FUNCTION = /^(-?[a-zA-Z][\w-]*)\((.*)\)$/s;

export interface CssFunction {
  name: string;
  body: string;
}

export function parseFunction(token: string): CssFunction | undefined {
  const match = FUNCTION.exec(token);
  return match ? { name: match[1], body: match[2].trim() } : undefined;
}

/** Splits where `separator` is outside parentheses and quotes; the parts keep their spaces. */
export function splitOutside(value: string, separator: string): string[] {
  const out: string[] = [];
  let depth = 0;
  let quote = "";
  let current = "";
  for (const ch of value) {
    if (quote) quote = ch === quote ? "" : quote;
    else if (ch === '"' || ch === "'") quote = ch;
    else if (ch === "(") depth++;
    else if (ch === ")") depth--;
    if (ch === separator && depth === 0 && !quote) {
      out.push(current);
      current = "";
    } else current += ch;
  }
  out.push(current);
  return out;
}

export const splitTopLevel = (value: string, separator = ","): string[] =>
  splitOutside(value, separator).map((part) => part.trim());
