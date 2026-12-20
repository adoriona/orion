export const cssLintFailed = (details: string): string => `Orion CSS lint failed:\n${details}`;
export const unknownHostType = (name: string): string =>
  `host schema: unknown type "${name}" (number, string, boolean, with ? for null)`;
