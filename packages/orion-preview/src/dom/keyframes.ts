import { cssValue } from "./css-value.ts";
import { type CoreDeclaration, DEFAULT_FONT_SIZE } from "./inline-style.ts";
import { TINT } from "./properties.ts";
import { ON_PICTURE, tintFilter } from "./tint.ts";

export interface CoreKeyframe {
  offset: number;
  easing: CoreDeclaration | undefined;
  declarations: CoreDeclaration[];
}

export interface CoreKeyframes {
  name: string;
  frames: CoreKeyframe[];
}

const PERCENT = 100;
const CONTEXT = { fontSize: DEFAULT_FONT_SIZE, fontFamilies: [] };

function declarationText(
  { property, kind, value }: CoreDeclaration,
  isPicture: boolean,
): string | undefined {
  if (property === TINT)
    return isPicture && value.kind === "color" ? `filter: ${tintFilter(value.rgba)};` : undefined;
  const text = cssValue(kind, value, { ...CONTEXT, property });
  return text === undefined ? undefined : `${property}: ${text};`;
}

function blockText({ name, frames }: CoreKeyframes, isPicture: boolean): string {
  const blocks = frames.map(({ offset, easing, declarations }) => {
    const all = easing ? [...declarations, easing] : declarations;
    const lines = all.map((declaration) => declarationText(declaration, isPicture));
    return `${offset * PERCENT}% { ${lines.filter(Boolean).join(" ")} }`;
  });
  return `@keyframes ${name}${isPicture ? ON_PICTURE : ""} { ${blocks.join(" ")} }`;
}

/** Each one twice: a tint only means something on a picture, where it is a filter. */
export const keyframesText = (all: readonly CoreKeyframes[]): string =>
  all.flatMap((one) => [blockText(one, false), blockText(one, true)]).join("\n");
