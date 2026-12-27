import { resolve } from "node:path";
import { mergeConfig, type Plugin, type ResolvedConfig } from "vite";
import { adapterDeps } from "./adapter-deps.ts";
import { buildConfig } from "./build-config.ts";
import { emitBundleAssets } from "./bundle-assets.ts";
import { cssErrorSink, reportedDiagnostics } from "./css-errors.ts";
import { type BundleFont, readFonts } from "./fonts.ts";
import { cssHotUpdate, loadCssModule, resolveCssImport } from "./css-module.ts";
import {
  type HostFiles,
  loadHostModule,
  resolveHostModule,
  writeHostTypes,
} from "./host-module.ts";
import {
  DEFAULT_ENTRY,
  DEFAULT_HOST_TYPES,
  DEFAULT_MOCKS,
  DEFAULT_PREVIEW,
  type OrionOptions,
  PERMISSIONS,
} from "./options.ts";
import { loadPicture } from "./picture-files.ts";
import { unknownPermission } from "./messages.ts";
import { previewMiddleware } from "./preview-server.ts";

import { CONTRACT_VERSION } from "./css/contract.ts";

const PLUGIN_NAME = "orion";

export default function orion(options: OrionOptions = {}): Plugin {
  const entry = options.entry ?? DEFAULT_ENTRY;
  let fonts: BundleFont[] = [];
  const contract = options.contract ?? CONTRACT_VERSION;
  const { permissions, hostApi, rewriteCss: rewrite } = options;
  const unknown = permissions?.find((name) => !PERMISSIONS.includes(name));
  if (unknown) throw new Error(unknownPermission(unknown, PERMISSIONS));
  const host: HostFiles = {
    schema: options.host,
    mocks: options.mocks ?? DEFAULT_MOCKS,
    types: options.hostTypes ?? DEFAULT_HOST_TYPES,
  };
  const page = {
    entry,
    fonts: () => fonts,
    host: Boolean(options.host),
    mode: options.preview ?? DEFAULT_PREVIEW,
  };
  let config: ResolvedConfig;
  let cssErrors = cssErrorSink("build");
  const root = () => config.root;

  return {
    name: PLUGIN_NAME,
    enforce: "pre",
    config(user, env) {
      const deps = adapterDeps(resolve(user.root ?? process.cwd()));
      return env.command === "build" ? mergeConfig(deps, buildConfig(entry)) : deps;
    },
    configResolved(resolved) {
      config = resolved;
      fonts = readFonts(options.fonts ?? [], root());
      cssErrors = cssErrorSink(resolved.command);
      writeHostTypes(root(), host);
    },
    resolveId: (source, importer) =>
      resolveHostModule(source) ?? resolveCssImport(source, importer),
    load(id) {
      return (
        loadHostModule(id, root(), host) ??
        (config.command === "build" ? loadPicture(this, id) : undefined) ??
        loadCssModule(this, id, root(), cssErrors, { contract, fonts, rewrite })
      );
    },
    hotUpdate({ file }) {
      if (host.schema && file === resolve(root(), host.schema)) writeHostTypes(root(), host);
      return cssHotUpdate(this.environment.moduleGraph, file);
    },
    configureServer(server) {
      if (host.schema) server.watcher.add(resolve(root(), host.schema));
      server.middlewares.use(previewMiddleware(server, page, root));
    },
    generateBundle() {
      emitBundleAssets(
        this,
        { fonts, contract, permissions, hostApi },
        root(),
        reportedDiagnostics(cssErrors),
      );
    },
  };
}
