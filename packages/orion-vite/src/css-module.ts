import { readFileSync } from "node:fs";
import { dirname, isAbsolute, relative, resolve } from "node:path";
import type { EnvironmentModuleGraph } from "vite";
import { STYLES_DIRTY_GLOBAL, STYLES_GLOBAL } from "./bridge.ts";
import { compileCss } from "./css/compile-css.ts";
import { formatErrors } from "./css/format-errors.ts";
import type { StyleTable } from "./css/types.ts";
import { cssLintFailed } from "./messages.ts";

// The virtual id must not end in .css, or Vite's own CSS plugins would take it.
const PREFIX = "\0orion-css:";
const SUFFIX = ".orion.js";
const CSS_EXTENSION = ".css";
const NODE_MODULES = "/node_modules/";

interface CssLoadContext {
  addWatchFile(id: string): void;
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

function styleModuleCode(key: string, table: StyleTable): string {
  const name = JSON.stringify(key);
  return [
    `const table = ${JSON.stringify(table)};`,
    `(globalThis.${STYLES_GLOBAL} ??= new Map()).set(${name}, table);`,
    `(globalThis.${STYLES_DIRTY_GLOBAL} ??= new Set()).add(${name});`,
    `if (import.meta.hot) import.meta.hot.accept();`,
  ].join("\n");
}

export function loadCssModule(context: CssLoadContext, id: string, root: string) {
  if (!id.startsWith(PREFIX)) return;
  const file = cssFileOf(id);
  context.addWatchFile(file);
  const { table, errors } = compileCss(readFileSync(file, "utf8"));
  const key = relative(root, file);
  if (errors.length > 0) {
    const message = cssLintFailed(formatErrors(key, errors));
    const { line, column } = errors[0];
    context.error({ message, id: file, loc: { file, line, column } });
  }
  return styleModuleCode(key, table);
}

export function cssHotUpdate(moduleGraph: EnvironmentModuleGraph, file: string) {
  if (!file.endsWith(CSS_EXTENSION)) return;
  const mod = moduleGraph.getModuleById(virtualId(file));
  if (!mod) return;
  moduleGraph.invalidateModule(mod);
  return [mod];
}
