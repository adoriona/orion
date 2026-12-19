import { resolve } from "node:path";
import type { Plugin, ResolvedConfig } from "vite";
import { adapterDeps } from "./adapter-deps.ts";
import { buildConfig } from "./build-config.ts";
import { emitBundleAssets } from "./bundle-assets.ts";
import { cssHotUpdate, loadCssModule, resolveCssImport } from "./css-module.ts";
import { DEFAULT_ENTRY, type OrionOptions } from "./options.ts";
import { previewMiddleware } from "./preview-server.ts";

const PLUGIN_NAME = "orion";

export default function orion(options: OrionOptions = {}): Plugin {
  const entry = options.entry ?? DEFAULT_ENTRY;
  const fonts = options.fonts ?? [];
  let config: ResolvedConfig;
  const root = () => config.root;

  return {
    name: PLUGIN_NAME,
    enforce: "pre",
    config(user, env) {
      if (env.command === "build") return buildConfig(entry);
      return adapterDeps(resolve(user.root ?? process.cwd()));
    },
    configResolved(resolved) {
      config = resolved;
    },
    resolveId: (source, importer) => resolveCssImport(source, importer),
    load(id) {
      return loadCssModule(this, id, root());
    },
    hotUpdate({ file }) {
      return cssHotUpdate(this.environment.moduleGraph, file);
    },
    configureServer(server) {
      server.middlewares.use(previewMiddleware(server, entry, fonts, root));
    },
    generateBundle() {
      emitBundleAssets(this, fonts, root());
    },
  };
}
