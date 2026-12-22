import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { fontNames } from "./font-file.ts";
import { unreadableFont } from "./messages.ts";

export interface FontOptions {
  /** The font file (`.ttf` or `.otf`), relative to the Vite root. */
  file: string;
  /** What `font-family` calls it; the name in the file by default. */
  family?: string;
  /** Which `font-weight` it is; the weight in the file by default. */
  weight?: number;
}

export type BundleFont = Required<FontOptions>;

function readFont(font: string | FontOptions, root: string): BundleFont {
  const options = typeof font === "string" ? { file: font } : font;
  const found = fontNames(readFileSync(resolve(root, options.file)));
  if (!found) throw new Error(unreadableFont(options.file));
  return { ...found, ...options };
}

export const readFonts = (fonts: readonly (string | FontOptions)[], root: string): BundleFont[] =>
  fonts.map((font) => readFont(font, root));
