import {
  PSEUDO_CLASSES_LATER,
  ROOT_PSEUDO_CLASS,
  ROOT_TAG,
  SUPPORTED_PSEUDO_CLASSES,
} from "./contract.ts";
import { fail } from "./lint-error.ts";
import { pseudoClassLater, unparsableSelector, unsupportedPseudoClass } from "./messages.ts";
import type { Compound } from "./types.ts";

const UNIVERSAL = "*";

type TokenHandler = (compound: Compound, name: string) => void;

function addPseudoClass(compound: Compound, name: string): void {
  if (name === ROOT_PSEUDO_CLASS) compound.tag = ROOT_TAG;
  else if (SUPPORTED_PSEUDO_CLASSES.has(name)) (compound.pseudo ??= []).push(name);
  else if (PSEUDO_CLASSES_LATER.has(name)) fail(pseudoClassLater(name));
  else fail(unsupportedPseudoClass(name));
}

const TOKEN_HANDLERS = new Map<string, TokenHandler>([
  [
    "",
    (compound, name) => {
      if (name !== UNIVERSAL) compound.tag = name;
    },
  ],
  [".", (compound, name) => (compound.classes ??= []).push(name)],
  ["#", (compound, name) => (compound.id = name)],
  [":", addPseudoClass],
]);

export function parseCompound(part: string): Compound {
  const compound: Compound = {};
  const token = /([.#:]?)(-?[_a-zA-Z][-_a-zA-Z0-9]*|\*)(\([^)]*\))?/gy;
  let match: RegExpExecArray | null;
  let consumed = 0;
  while ((match = token.exec(part))) {
    consumed = token.lastIndex;
    const [, kind, name] = match;
    TOKEN_HANDLERS.get(kind)!(compound, name);
  }
  if (consumed !== part.length) fail(unparsableSelector(part));
  return compound;
}
