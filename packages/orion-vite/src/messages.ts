export const cssLintFailed = (details: string): string => `Orion CSS lint failed:\n${details}`;
export const unknownHostType = (name: string): string =>
  `host schema: unknown type "${name}" (number, string, boolean, with ? for null)`;
export const unreadableFont = (file: string): string =>
  `orion: "${file}" is not a TrueType or OpenType font`;
export const unknownPermission = (name: string, known: readonly string[]): string =>
  `orion: unknown permission "${name}" (use ${known.join(", ")})`;
