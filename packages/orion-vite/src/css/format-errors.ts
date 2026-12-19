import type { CssError } from "./types.ts";

export function formatErrors(file: string, errors: CssError[]): string {
  return errors.map((e) => `${file}:${e.line}:${e.column}: ${e.message}`).join("\n");
}
