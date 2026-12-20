const CSS_ERRORS_ENV = "ORION_CSS_ERRORS";
const REPORT = "report";

export type CssErrorMode = "fail" | "report" | "notify";

export interface CssErrorSink {
  mode: CssErrorMode;
  diagnostics: Map<string, string>;
}

export function cssErrorSink(command: "build" | "serve"): CssErrorSink {
  const mode: CssErrorMode =
    command === "serve" ? "notify" : process.env[CSS_ERRORS_ENV] === REPORT ? "report" : "fail";
  return { mode, diagnostics: new Map() };
}

export const reportedDiagnostics = (sink: CssErrorSink): string[] =>
  sink.mode === "report" ? [...sink.diagnostics.values()] : [];
