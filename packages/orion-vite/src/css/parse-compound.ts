import {
  CONTRACT_VERSION,
  PSEUDO_CLASSES_LATER,
  PSEUDO_SINCE,
  ROOT_PSEUDO_CLASS,
  ROOT_TAG,
  SUPPORTED_PSEUDO_CLASSES,
} from "./contract.ts";
import { fail } from "./lint-error.ts";
import {
  newerContract,
  pseudoClassLater,
  unparsableSelector,
  unsupportedPseudoClass,
} from "./messages.ts";
import type { Compound } from "./types.ts";

const UNIVERSAL = "*";

type TokenHandler = (compound: Compound, name: string, contract: number) => void;

function addPseudoClass(compound: Compound, name: string, contract: number): void {
  const since = PSEUDO_SINCE.get(name) ?? 0;
  if (since > contract) fail(newerContract(`:${name}`, since, contract));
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

export function parseCompound(part: string, contract = CONTRACT_VERSION): Compound {
  const compound: Compound = {};
  const token = /([.#:]?)(-?[_a-zA-Z][-_a-zA-Z0-9]*|\*)(\([^)]*\))?/gy;
  let match: RegExpExecArray | null;
  let consumed = 0;
  while ((match = token.exec(part))) {
    consumed = token.lastIndex;
    const [, kind, name] = match;
    TOKEN_HANDLERS.get(kind)!(compound, name, contract);
  }
  if (consumed !== part.length) fail(unparsableSelector(part));
  return compound;
}
