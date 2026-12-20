import { unsupportedPseudo } from "../messages.ts";
import { field, listOrEmpty, textOrNone } from "./json-fields.ts";

export const PSEUDO_CLASSES = [
  "hover",
  "active",
  "first-child",
  "last-child",
  "focus",
  "focus-visible",
  "focus-within",
  "disabled",
] as const;
export type PseudoClass = (typeof PSEUDO_CLASSES)[number];

const POINTER_PSEUDO_CLASSES: ReadonlySet<PseudoClass> = new Set([
  "hover",
  "active",
  "focus",
  "focus-visible",
  "focus-within",
]);
const CHILD_COMBINATOR = "child";
const ID_WEIGHT = 10_000;
const CLASS_WEIGHT = 100;
const TAG_WEIGHT = 1;

export interface Compound {
  tag?: string;
  id?: string;
  classes: string[];
  pseudo: PseudoClass[];
  child: boolean;
}

function parsePseudo(value: unknown): PseudoClass {
  const name = textOrNone(value);
  const pseudo = PSEUDO_CLASSES.find((known) => known === name);
  if (!pseudo) throw new Error(unsupportedPseudo(name));
  return pseudo;
}

export function parseCompound(json: unknown): Compound {
  const classes = listOrEmpty(field(json, "classes")).filter(
    (name): name is string => typeof name === "string",
  );
  return {
    tag: textOrNone(field(json, "tag")),
    id: textOrNone(field(json, "id")),
    classes,
    pseudo: listOrEmpty(field(json, "pseudo")).map(parsePseudo),
    child: field(json, "combinator") === CHILD_COMBINATOR,
  };
}

export const specificity = (compound: Compound): number =>
  (compound.id === undefined ? 0 : ID_WEIGHT) +
  (compound.classes.length + compound.pseudo.length) * CLASS_WEIGHT +
  (compound.tag === undefined ? 0 : TAG_WEIGHT);

export const usesPointerState = (compound: Compound): boolean =>
  compound.pseudo.some((pseudo) => POINTER_PSEUDO_CLASSES.has(pseudo));
