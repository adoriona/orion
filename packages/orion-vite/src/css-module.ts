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
import type { RewriteCss } from "./options.ts";

// The virtual id must not end in .css, or Vite's own CSS plugins would take it.
const PREFIX = "\0orion-css:";
const SUFFIX = ".orion.js";
const CSS_EXTENSION = ".css";
const NODE_MODULES = "/node_modules/";
/** `import table from "./x.css?table"` hands the table over instead of putting it on. */
const TABLE = "table";

interface CssLoadContext {
  addWatchFile(id: string): void;
  warn(message: string): void;
  error(error: {
    message: string;
    id: string;
    loc: { file: string; line: number; column: number };
  }): never;
}

const virtualId = (file: string, query = ""): string => PREFIX + file + SUFFIX + query;

function sheetOf(id: string): { file: string; query: string } {
  const end = id.lastIndexOf(SUFFIX);
  return { file: id.slice(PREFIX.length, end), query: id.slice(end + SUFFIX.length) };
}

export function resolveCssImport(source: string, importer: string | undefined): string | undefined {
  const [path, query] = source.split("?");
  if (!path.endsWith(CSS_EXTENSION) || !importer || importer.includes(NODE_MODULES)) return;
  if (query !== undefined && !new URLSearchParams(query).has(TABLE)) return;
  const from = importer.startsWith(PREFIX) ? sheetOf(importer).file : importer.split("?")[0];
  const file = isAbsolute(path) ? path : resolve(dirname(from), path);
  return virtualId(file, query && `?${query}`);
}

function tableModuleCode(folder: string, table: StyleTable): string {
  const { imports, code } = importedPictures(table, folder);
  return [...imports, `export default ${code};`].join("\n");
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
  { rewrite, ...target }: CompileTarget & { rewrite?: RewriteCss },
) {
  if (!id.startsWith(PREFIX)) return;
  const { file, query } = sheetOf(id);
  context.addWatchFile(file);
  const written = readFileSync(file, "utf8");
  const source = rewrite ? rewrite(written, file, new URLSearchParams(query)) : written;
  const { table, errors } = compileCss(source, target);
  const key = relative(root, file) + query;
  const text = errors.length > 0 ? formatErrors(key, errors) : null;
  sink.diagnostics.delete(key);
  if (text && sink.mode === "fail") {
    const { line, column } = errors[0];
    context.error({ message: cssLintFailed(text), id: file, loc: { file, line, column } });
  }
  if (text) sink.diagnostics.set(key, text);
  if (text && sink.mode === "notify") context.warn(cssLintFailed(text));
  if (query) return tableModuleCode(dirname(file), table);
  return styleModuleCode(key, dirname(file), table, sink.mode === "notify" ? text : undefined);
}

export function cssHotUpdate(moduleGraph: EnvironmentModuleGraph, file: string) {
  if (!file.endsWith(CSS_EXTENSION)) return;
  const id = virtualId(file);
  const changed = [...moduleGraph.idToModuleMap.values()].filter((mod) => mod.id?.startsWith(id));
  if (changed.length === 0) return;
  for (const mod of changed) moduleGraph.invalidateModule(mod);
  return changed;
}
