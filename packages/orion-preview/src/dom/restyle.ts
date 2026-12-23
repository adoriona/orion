import { type CoreDeclaration, DEFAULT_FONT_SIZE, inlineStyle } from "./inline-style.ts";
import { matchingRules } from "./rule-order.ts";
import type { SheetRule } from "./style-table.ts";
import type { TintTarget } from "./tint.ts";

const STYLE_ATTRIBUTE = "style";
const PICTURE_TAG = "IMG";

export interface RestyleInput {
  root: HTMLElement;
  rules: readonly SheetRule[];
  fontFamilies: readonly string[];
  /** What the UI set with `style` on that element; it wins over the rules. */
  inline: (element: Element) => CoreDeclaration[];
  written: WeakMap<Element, string>;
  recoloured: TintTarget["recoloured"];
}

function styleElement(input: RestyleInput, element: Element, parentFontSize: number): number {
  const rules = matchingRules(input.rules, (selector) => element.matches(selector));
  const declarations = rules.flatMap((rule) => rule.declarations).concat(input.inline(element));
  const { cssText, fontSize } = inlineStyle(declarations, {
    parentFontSize,
    fontFamilies: input.fontFamilies,
    isRoot: element === input.root,
    tint: { isPicture: element.tagName === PICTURE_TAG, recoloured: input.recoloured },
  });
  if (input.written.get(element) !== cssText) {
    element.setAttribute(STYLE_ATTRIBUTE, cssText);
    input.written.set(element, cssText);
  }
  return fontSize;
}

export function restyle(input: RestyleInput): void {
  const pending: [Element, number][] = [[input.root, DEFAULT_FONT_SIZE]];
  for (let next = pending.pop(); next; next = pending.pop()) {
    const fontSize = styleElement(input, next[0], next[1]);
    for (const child of Array.from(next[0].children)) pending.push([child, fontSize]);
  }
}
