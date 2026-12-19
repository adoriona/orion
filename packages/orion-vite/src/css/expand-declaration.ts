import { CONTRACT_LATER, SIDES } from "./contract.ts";
import { fail } from "./lint-error.ts";
import {
  IMPORTANT_UNSUPPORTED,
  later,
  PER_SIDE_BORDER_LATER,
  takesOneValue,
  unknownProperty,
  UNSUPPORTED_PROPERTIES,
  VAR_CALC_LATER,
} from "./messages.ts";
import { PROPERTIES } from "./properties.ts";
import { splitValue } from "./split-value.ts";
import type { Declaration, PropertyValue } from "./types.ts";

const IMPORTANT = /!important$/i;
const VAR_OR_CALC = /var\(|calc\(/;
const PER_SIDE_BORDERS = new Set(SIDES.map((side) => `border-${side}`));

function checkInContract(prop: string, value: string): void {
  if (IMPORTANT.test(value)) fail(IMPORTANT_UNSUPPORTED);
  if (VAR_OR_CALC.test(value)) fail(VAR_CALC_LATER);
  const unsupported = UNSUPPORTED_PROPERTIES.get(prop);
  if (unsupported) fail(unsupported);
  if (CONTRACT_LATER.has(prop)) fail(later(prop));
}

function propertyValue(prop: string, value: string): PropertyValue {
  const tokens = splitValue(value);
  const single = () => (tokens.length === 1 ? tokens[0] : fail(takesOneValue(prop)));
  return { prop, tokens, single };
}

export function expandDeclaration(prop: string, raw: string): Declaration[] {
  const value = raw.trim();
  checkInContract(prop, value);
  const expand = PROPERTIES.get(prop);
  if (expand) return expand(propertyValue(prop, value));
  if (PER_SIDE_BORDERS.has(prop)) fail(PER_SIDE_BORDER_LATER);
  return fail(unknownProperty(prop));
}
