import type { CoreValue } from "./core-value.ts";
import { cssValue, fontSizePixels } from "./css-value.ts";
import { fontFamilyText } from "./fonts.ts";
import { ANIMATION_NAME, LONGHANDS, type ValueKind } from "./properties.ts";
import { pictureAnimations, type TintTarget, tintEntries } from "./tint.ts";

export interface CoreDeclaration {
  property: string;
  kind: ValueKind;
  value: CoreValue;
}

export interface ElementContext {
  parentFontSize: number;
  fontFamilies: readonly string[];
  isRoot: boolean;
  tint: TintTarget;
}

export interface InlineStyle {
  cssText: string;
  fontSize: number;
}

export type Entry = [string, string];

export const DEFAULT_FONT_SIZE = 16;
const DEFAULT_LINE_HEIGHT = 1.25;
const BLACK = "rgba(0, 0, 0, 1)";

const BOX_DEFAULTS: Entry[] = [
  ["box-sizing", "border-box"],
  ["display", "block"],
  ["position", "relative"],
  ["border", `0 solid ${BLACK}`],
  ["scrollbar-width", "none"],
];

const ELEMENT_RESET: Entry[] = [["all", "unset"], ...BOX_DEFAULTS];

const ROOT_RESET: Entry[] = [
  ["all", "initial"],
  ...BOX_DEFAULTS,
  ["font-size", `${DEFAULT_FONT_SIZE}px`],
  ["line-height", String(DEFAULT_LINE_HEIGHT)],
  ["color", BLACK],
  ["text-align", "start"],
  ["direction", "ltr"],
  ["font-weight", "400"],
  ["font-synthesis", "none"],
];

/** Without these, the rest of the sheet shows around the piece in `object-view-box`. */
const PICTURE_CLIP: Entry[] = [
  ["overflow", "clip"],
  ["overflow-clip-margin", "content-box"],
];

const ROOT_SIZE: Entry[] = [
  ["width", "100%"],
  ["height", "100%"],
];

export function computedFontSize(declarations: CoreDeclaration[], parentSize: number): number {
  let size = parentSize;
  for (const { kind, value } of declarations) {
    if (kind === "fontSize") size = fontSizePixels(value, parentSize) ?? size;
  }
  return size;
}

function resetFor({ isRoot, fontFamilies }: ElementContext): Entry[] {
  if (!isRoot) return ELEMENT_RESET;
  if (fontFamilies.length === 0) return ROOT_RESET;
  return [...ROOT_RESET, ["font-family", fontFamilyText([], fontFamilies)]];
}

function adaptToPicture(entries: Map<string, string>): void {
  for (const [property, text] of PICTURE_CLIP) entries.set(property, text);
  const names = entries.get(ANIMATION_NAME);
  if (names) entries.set(ANIMATION_NAME, pictureAnimations(names));
}

export function inlineStyle(declarations: CoreDeclaration[], context: ElementContext): InlineStyle {
  const fontSize = computedFontSize(declarations, context.parentFontSize);
  const { fontFamilies, isRoot } = context;
  const entries = new Map(resetFor(context));
  for (const { property, kind, value } of declarations) {
    const text = cssValue(kind, value, { property, fontSize, fontFamilies });
    if (text === undefined) continue;
    for (const longhand of LONGHANDS.get(property) ?? [property]) entries.set(longhand, text);
  }
  for (const [property, text] of tintEntries(declarations, context.tint))
    entries.set(property, text);
  if (context.tint.isPicture) adaptToPicture(entries);
  if (isRoot) for (const [property, text] of ROOT_SIZE) entries.set(property, text);
  const cssText = [...entries].map(([property, text]) => `${property}: ${text};`).join(" ");
  return { cssText, fontSize };
}
