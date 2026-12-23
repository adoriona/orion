import { resolve } from "node:path";
import type { StyleTable } from "./css/types.ts";

const LEFT_AS_IS = /^(?:[a-z][a-z\d+.-]*:|\/)/i;
const PUBLIC_ROOT = /^\/+/;

export interface TableModule {
  imports: string[];
  code: string;
}

/**
 * The table as JavaScript. A `url()` relative to the style sheet becomes an import, so Vite bundles
 * the file like one a component imports; `host:` names, data URLs and `/public` paths stay text.
 */
export function importedPictures(table: StyleTable, folder: string): TableModule {
  const names = new Map<string, string>();
  const text = JSON.stringify(table, (key, value: unknown) => {
    if (key !== "url" || typeof value !== "string") return value;
    if (LEFT_AS_IS.test(value)) return value.replace(PUBLIC_ROOT, "");
    const file = resolve(folder, value);
    const name = names.get(file) ?? `picture${names.size}`;
    names.set(file, name);
    return `@@${name}@@`;
  });
  return {
    imports: [...names].map(([file, name]) => `import ${name} from ${JSON.stringify(file)};`),
    code: text.replace(/"@@(picture\d+)@@"/g, "$1"),
  };
}
