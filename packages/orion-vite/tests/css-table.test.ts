import assert from "node:assert/strict";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { cssErrorSink } from "../src/css-errors.ts";
import { loadCssModule, resolveCssImport } from "../src/css-module.ts";
import type { RewriteCss } from "../src/options.ts";

const context = {
  addWatchFile: () => undefined,
  warn: () => undefined,
  error: ({ message }: { message: string }) => {
    throw new Error(message);
  },
};

function moduleOf(source: string, css: string, rewrite?: RewriteCss): string | undefined {
  const folder = mkdtempSync(join(tmpdir(), "orion-table-"));
  try {
    writeFileSync(join(folder, "app.css"), css);
    const id = resolveCssImport(source, join(folder, "app.ts"));
    return id && loadCssModule(context, id, folder, cssErrorSink("build"), { rewrite });
  } finally {
    rmSync(folder, { recursive: true });
  }
}

test("a style sheet puts itself on, and one asked for as a table only hands it over", () => {
  const css = ".a { width: 4px; }";
  assert.match(moduleOf("./app.css", css) ?? "", /\.set\("app\.css", table\)/);
  const table = moduleOf("./app.css?table", css) ?? "";
  assert.match(table, /^export default \{"version":\d+,"rules":\[/);
  assert.doesNotMatch(table, /globalThis/);
});

test("a table has the pictures and the errors of its sheet", () => {
  const picture = ".a { border-image: url(frame.png) 4; }";
  assert.match(moduleOf("./app.css?table", picture) ?? "", /^import picture0 from ".*frame\.png";/);
  assert.throws(() => moduleOf("./app.css?table", ".a { float: left; }"), /app\.css\?table:1:6/);
});

test("any other query is left to Vite", () => {
  assert.equal(moduleOf("./app.css?raw", ".a { width: 4px; }"), undefined);
});

test("the app can rewrite a sheet for what its import asks", () => {
  const inks: Record<string, string> = { dark: "#fff", light: "#000" };
  const rewrite: RewriteCss = (source, file, query) => {
    assert.match(file, /app\.css$/);
    return source.replace("$ink", inks[query.get("look") ?? "light"]);
  };
  const css = ".a { color: $ink; }";
  assert.match(moduleOf("./app.css?table&look=dark", css, rewrite) ?? "", /\[1,1,1,1\]/);
  assert.match(moduleOf("./app.css", css, rewrite) ?? "", /\[0,0,0,1\]/);
});
