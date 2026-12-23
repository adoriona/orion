import type { CoreDeclaration, Entry } from "./inline-style.ts";
import { BORDER_IMAGE_SOURCE, TINT } from "./properties.ts";

/** How the browser shows a tint: a filter on a picture, a recoloured copy of a frame. */
export interface TintTarget {
  isPicture: boolean;
  /** The copy of a picture in that tint, once it is ready. */
  recoloured(url: string, rgba: readonly number[]): string | undefined;
}

const WHITE = 1;
/** Ends the name of the keyframes a picture plays: its tint is a filter there. */
export const ON_PICTURE = "-on-picture";
const NONE = "none";
const SEPARATOR = ", ";

export const pictureAnimations = (names: string): string =>
  names
    .split(SEPARATOR)
    .map((name) => (name === NONE ? name : name + ON_PICTURE))
    .join(SEPARATOR);

export function tintFilter([red = 1, green = 1, blue = 1, alpha = 1]: readonly number[]): string {
  const rows = [
    [red, 0, 0, 0, 0],
    [0, green, 0, 0, 0],
    [0, 0, blue, 0, 0],
    [0, 0, 0, alpha, 0],
  ];
  const matrix = rows.map((row) => row.join(" ")).join(" ");
  const svg =
    `<svg xmlns="http://www.w3.org/2000/svg"><filter id="t" color-interpolation-filters="sRGB">` +
    `<feColorMatrix values="${matrix}"/></filter></svg>`;
  return `url("data:image/svg+xml,${encodeURIComponent(svg)}#t")`;
}

export function tintEntries(declarations: CoreDeclaration[], target: TintTarget): Entry[] {
  const last = (property: string) =>
    declarations.findLast((declaration) => declaration.property === property)?.value;
  const tint = last(TINT);
  if (tint?.kind !== "color" || tint.rgba.every((channel) => channel === WHITE)) return [];
  if (target.isPicture) return [["filter", tintFilter(tint.rgba)]];
  const source = last(BORDER_IMAGE_SOURCE);
  const copy = source?.kind === "url" ? target.recoloured(source.url, tint.rgba) : undefined;
  return copy ? [[BORDER_IMAGE_SOURCE, `url(${JSON.stringify(copy)})`]] : [];
}
