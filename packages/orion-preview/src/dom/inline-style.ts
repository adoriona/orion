import type { CoreValue } from "./core-value.ts";
import { cssValue, fontSizePixels } from "./css-value.ts";
import type { ValueKind } from "./properties.ts";

export interface CoreDeclaration {
  property: string;
  kind: ValueKind;
  value: CoreValue;
}

export interface RootFont {
  fontFamily: string | null;
}

export interface InlineStyle {
  cssText: string;
  fontSize: number;
}

type Entry = [string, string];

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

function resetFor(root: RootFont | null): Entry[] {
  if (!root) return ELEMENT_RESET;
  return root.fontFamily ? [...ROOT_RESET, ["font-family", root.fontFamily]] : ROOT_RESET;
}

export function inlineStyle(
  declarations: CoreDeclaration[],
  parentFontSize: number,
  root: RootFont | null,
): InlineStyle {
  const fontSize = computedFontSize(declarations, parentFontSize);
  const entries = new Map(resetFor(root));
  for (const { property, kind, value } of declarations) {
    const text = cssValue(kind, value, { property, fontSize });
    if (text !== undefined) entries.set(property, text);
  }
  if (root) for (const [property, text] of ROOT_SIZE) entries.set(property, text);
  const cssText = [...entries].map(([property, text]) => `${property}: ${text};`).join(" ");
  return { cssText, fontSize };
}
