import { fail } from "./lint-error.ts";
import { notANumber } from "./messages.ts";

export function parseNumber(token: string): number {
  const n = Number(token.endsWith("%") ? Number(token.slice(0, -1)) / 100 : token);
  return Number.isFinite(n) ? n : fail(notANumber(token));
}
