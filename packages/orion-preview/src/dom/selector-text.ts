import type { Compound } from "./compound.ts";

export const ROOT_TAG = "root";
export const ROOT_ATTRIBUTE = "data-orion-root";

const ROOT_SELECTOR = `[${ROOT_ATTRIBUTE}]`;
const NEVER = ":not(*)";
const UNIVERSAL = "*";
const DESCENDANT = " ";
const CHILD = " > ";
const ID_PREFIX = "#";
const CLASS_PREFIX = ".";
const PSEUDO_PREFIX = ":";
const HEX_RADIX = 16;
const REPLACEMENT = "�";
const LAST_CONTROL = 0x1f;
const DELETE = 0x7f;
const PLAIN = /^[\w-]$/;
const DIGIT = /^\d$/;

function escapeChar(char: string, index: number, value: string): string {
  const code = char.codePointAt(0)!;
  if (code === 0) return REPLACEMENT;
  const control = code <= LAST_CONTROL || code === DELETE;
  const leadingDigit = DIGIT.test(char) && (index === 0 || (index === 1 && value[0] === "-"));
  if (control || leadingDigit) return `\\${code.toString(HEX_RADIX)} `;
  if (index === 0 && char === "-" && value.length === 1) return `\\${char}`;
  return PLAIN.test(char) || code > DELETE ? char : `\\${char}`;
}

export function escapeIdent(value: string): string {
  return [...value].map((char, index) => escapeChar(char, index, value)).join("");
}

const part = (prefix: string, name: string): string =>
  name === "" ? NEVER : prefix + escapeIdent(name);

function tagText(tag: string | undefined): string {
  if (tag === undefined) return "";
  return tag === ROOT_TAG ? ROOT_SELECTOR : part("", tag);
}

function compoundText(compound: Compound): string {
  const id = compound.id === undefined ? "" : part(ID_PREFIX, compound.id);
  const classes = compound.classes.map((name) => part(CLASS_PREFIX, name)).join("");
  const pseudo = compound.pseudo.map((name) => PSEUDO_PREFIX + name).join("");
  return tagText(compound.tag) + id + classes + pseudo || UNIVERSAL;
}

export function selectorText(compounds: readonly Compound[]): string {
  return compounds
    .map((compound, index) => {
      if (index === 0) return compoundText(compound);
      return (compound.child ? CHILD : DESCENDANT) + compoundText(compound);
    })
    .join("");
}
