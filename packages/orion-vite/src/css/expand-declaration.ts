import { CONTRACT_LATER, CONTRACT_VERSION, PROPERTY_SINCE, VALUES_SINCE } from "./contract.ts";
import { fail } from "./lint-error.ts";
import {
  IMPORTANT_UNSUPPORTED,
  later,
  newerContract,
  takesOneValue,
  unknownProperty,
  UNSUPPORTED_PROPERTIES,
  VAR_CALC_LATER,
} from "./messages.ts";
import { PROPERTIES } from "./properties.ts";
import { splitValue } from "./split-value.ts";
import type { Declaration, PropertyValue } from "./types.ts";

const IMPORTANT = /!important$/i;
/** Tables always had the width of each side, before CSS could name them. */
const SIDE_WIDTH = /^border-\w+-width$/;
const VAR_OR_CALC = /var\(|calc\(/;

function checkVersion(prop: string, contract: number): void {
  const since = PROPERTY_SINCE.get(prop) ?? 0;
  if (since > contract) fail(newerContract(prop, since, contract));
}

function checkInContract(prop: string, value: string, contract: number): void {
  if (IMPORTANT.test(value)) fail(IMPORTANT_UNSUPPORTED);
  if (VAR_OR_CALC.test(value)) fail(VAR_CALC_LATER);
  const unsupported = UNSUPPORTED_PROPERTIES.get(prop);
  if (unsupported) fail(unsupported);
  if (CONTRACT_LATER.has(prop)) fail(later(prop));
  checkVersion(prop, contract);
  const newer = VALUES_SINCE.find((entry) => entry.prop === prop && entry.value.test(value));
  if (newer && newer.since > contract)
    fail(newerContract(`${prop}: ${value}`, newer.since, contract));
}

function propertyValue(prop: string, value: string): PropertyValue {
  const tokens = splitValue(value);
  const single = () => (tokens.length === 1 ? tokens[0] : fail(takesOneValue(prop)));
  return { prop, tokens, single };
}

export function expandDeclaration(
  prop: string,
  raw: string,
  contract = CONTRACT_VERSION,
): Declaration[] {
  const value = raw.trim();
  checkInContract(prop, value, contract);
  const expand = PROPERTIES.get(prop);
  if (!expand) return fail(unknownProperty(prop));
  const declarations = expand(propertyValue(prop, value));
  for (const [longhand] of declarations) {
    if (!SIDE_WIDTH.test(longhand)) checkVersion(longhand, contract);
  }
  return declarations;
}
