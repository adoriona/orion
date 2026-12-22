import type { PreviewFont } from "../start-options.ts";

const PREFIX = "orion ";
const SEPARATOR = ", ";

/** Named apart from the fonts installed in the computer, which must never stand in for one. */
const browserName = (family: string): string => PREFIX + family.toLowerCase();

/** The `font-family` text for a list of names: those of the bundle, then its other families. */
export function fontFamilyText(wanted: readonly string[], declared: readonly string[]): string {
  const known = new Set(declared.map(browserName));
  const order = new Set([...wanted.map(browserName).filter((name) => known.has(name)), ...known]);
  return [...order].map((name) => JSON.stringify(name)).join(SEPARATOR);
}

/** Loads the fonts and returns the names of their families, in order. */
export async function loadDomFonts(fonts: readonly PreviewFont[]): Promise<string[]> {
  const faces = await Promise.all(
    fonts.map(({ url, family, weight }) => {
      const source = `url(${JSON.stringify(url)})`;
      return new FontFace(browserName(family), source, { weight: String(weight) }).load();
    }),
  );
  // Faces of one family and weight are tried from the last added, so the first goes last.
  for (let i = faces.length - 1; i >= 0; i--) document.fonts.add(faces[i]);
  return [...new Set(fonts.map(({ family }) => family))];
}
