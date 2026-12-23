import {
  KEYFRAME_OFFSET,
  KEYFRAMES_SHAPE,
  STYLE_DECLARATION_SHAPE,
  STYLE_EMPTY_SELECTOR,
  STYLE_MISSING_DECLARATIONS,
  STYLE_MISSING_RULES,
  STYLE_MISSING_SELECTOR,
  styleVersion,
  unsupportedProperty,
} from "../messages.ts";
import { parseCompound, specificity, usesPointerState } from "./compound.ts";
import { parseCoreValue } from "./core-value.ts";
import type { CoreDeclaration } from "./inline-style.ts";
import { field, unsignedInteger } from "./json-fields.ts";
import type { CoreKeyframe, CoreKeyframes } from "./keyframes.ts";
import { PROPERTY_KINDS } from "./properties.ts";
import { selectorText } from "./selector-text.ts";

export interface SheetRule {
  selector: string;
  specificity: number;
  declarations: CoreDeclaration[];
  pointerState: boolean;
}

export interface StyleSheet {
  rules: SheetRule[];
  keyframes: CoreKeyframes[];
}

const EASING = "animation-timing-function";
const TABLE_VERSION = 0;
const DECLARATION_LENGTH = 2;

function requireList(json: unknown, key: string, missing: string): unknown[] {
  const value = field(json, key);
  if (!Array.isArray(value)) throw new Error(missing);
  return value;
}

function declarationOf(property: string, value: unknown): CoreDeclaration {
  const kind = PROPERTY_KINDS.get(property);
  if (!kind) throw new Error(unsupportedProperty(property));
  return { property, kind, value: parseCoreValue(value, property) };
}

export const parseInlineValue = (property: string, value: unknown): CoreDeclaration | null =>
  value === null ? null : declarationOf(property, value);

function parseDeclaration(json: unknown): CoreDeclaration {
  if (!Array.isArray(json) || json.length !== DECLARATION_LENGTH) {
    throw new Error(STYLE_DECLARATION_SHAPE);
  }
  return declarationOf(typeof json[0] === "string" ? json[0] : "", json[1]);
}

function parseRule(json: unknown): SheetRule {
  const compounds = requireList(json, "selector", STYLE_MISSING_SELECTOR).map(parseCompound);
  if (compounds.length === 0) throw new Error(STYLE_EMPTY_SELECTOR);
  const declarations = requireList(json, "declarations", STYLE_MISSING_DECLARATIONS);
  return {
    selector: selectorText(compounds),
    specificity: compounds.reduce((sum, compound) => sum + specificity(compound), 0),
    declarations: declarations.map(parseDeclaration),
    pointerState: compounds.some(usesPointerState),
  };
}

function parseKeyframe(json: unknown): CoreKeyframe {
  const offset = field(json, "offset");
  if (typeof offset !== "number") throw new Error(KEYFRAME_OFFSET);
  const easing = field(json, "easing");
  const declarations = requireList(json, "declarations", STYLE_MISSING_DECLARATIONS);
  return {
    offset,
    easing: easing === undefined ? undefined : declarationOf(EASING, easing),
    declarations: declarations.map(parseDeclaration),
  };
}

function parseKeyframes(json: unknown): CoreKeyframes {
  const frames = requireList(json, "frames", KEYFRAMES_SHAPE);
  return { name: String(field(json, "name") ?? ""), frames: frames.map(parseKeyframe) };
}

export function parseStyleTable(json: unknown): StyleSheet {
  const version = unsignedInteger(field(json, "version"));
  if (version !== TABLE_VERSION) throw new Error(styleVersion(version, TABLE_VERSION));
  const keyframes = field(json, "keyframes");
  return {
    rules: requireList(json, "rules", STYLE_MISSING_RULES).map(parseRule),
    keyframes: Array.isArray(keyframes) ? keyframes.map(parseKeyframes) : [],
  };
}
