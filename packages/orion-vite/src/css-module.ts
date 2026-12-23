import { readFileSync } from "node:fs";
import { dirname, isAbsolute, relative, resolve } from "node:path";
import type { EnvironmentModuleGraph } from "vite";
import { CSS_ERRORS_GLOBAL, STYLES_DIRTY_GLOBAL, STYLES_GLOBAL } from "./bridge.ts";
import type { CssErrorSink } from "./css-errors.ts";
import { compileCss } from "./css/compile-css.ts";
import { formatErrors } from "./css/format-errors.ts";
import type { CompileTarget, StyleTable } from "./css/types.ts";
import { importedPictures } from "./css-pictures.ts";
import { cssLintFailed } from "./messages.ts";

// The virtual id must not end in .css, or Vite's own CSS plugins would take it.
const PREFIX = "\0orion-css:";
const SUFFIX = ".orion.js";
const CSS_EXTENSION = ".css";
const NODE_MODULES = "/node_modules/";

interface CssLoadContext {
  addWatchFile(id: string): void;
  warn(message: string): void;
  error(error: {
    message: string;
    id: string;
    loc: { file: string; line: number; column: number };
  }): never;
}

const virtualId = (file: string): string => PREFIX + file + SUFFIX;
const cssFileOf = (id: string): string => id.slice(PREFIX.length, -SUFFIX.length);

export function resolveCssImport(source: string, importer: string | undefined): string | undefined {
  if (!source.endsWith(CSS_EXTENSION) || !importer || importer.includes(NODE_MODULES)) return;
  const from = importer.startsWith(PREFIX) ? cssFileOf(importer) : importer.split("?")[0];
  const file = isAbsolute(source) ? source : resolve(dirname(from), source);
  return virtualId(file);
}

function styleModuleCode(
  key: string,
  folder: string,
  table: StyleTable,
  notify: string | null | undefined,
): string {
  const name = JSON.stringify(key);
  const { imports, code } = importedPictures(table, folder);
  return [
    ...imports,
    `const table = ${code};`,
    `(globalThis.${STYLES_GLOBAL} ??= new Map()).set(${name}, table);`,
    `(globalThis.${STYLES_DIRTY_GLOBAL} ??= new Set()).add(${name});`,
    ...(notify === undefined
      ? []
      : [`globalThis.${CSS_ERRORS_GLOBAL}?.(${name}, ${JSON.stringify(notify)});`]),
    `if (import.meta.hot) import.meta.hot.accept();`,
  ].join("\n");
}

export function loadCssModule(
  context: CssLoadContext,
  id: string,
  root: string,
  sink: CssErrorSink,
  target: CompileTarget,
) {
  if (!id.startsWith(PREFIX)) return;
  const file = cssFileOf(id);
  context.addWatchFile(file);
  const { table, errors } = compileCss(readFileSync(file, "utf8"), target);
  const key = relative(root, file);
  const text = errors.length > 0 ? formatErrors(key, errors) : null;
  sink.diagnostics.delete(key);
  if (text && sink.mode === "fail") {
    const { line, column } = errors[0];
    context.error({ message: cssLintFailed(text), id: file, loc: { file, line, column } });
  }
  if (text) sink.diagnostics.set(key, text);
  if (text && sink.mode === "notify") context.warn(cssLintFailed(text));
  return styleModuleCode(key, dirname(file), table, sink.mode === "notify" ? text : undefined);
}

export function cssHotUpdate(moduleGraph: EnvironmentModuleGraph, file: string) {
  if (!file.endsWith(CSS_EXTENSION)) return;
  const mod = moduleGraph.getModuleById(virtualId(file));
  if (!mod) return;
  moduleGraph.invalidateModule(mod);
  return [mod];
}
