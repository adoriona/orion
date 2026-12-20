import { readFileSync } from "node:fs";
import { basename, resolve } from "node:path";
import { APP_FILE } from "./build-config.ts";

const MANIFEST_FILE = "orion.json";
const MANIFEST_VERSION = 0;
const FONTS_DIR = "fonts";

interface AssetEmitter {
  emitFile(file: { type: "asset"; fileName: string; source: string | Uint8Array }): string;
}

export interface BundleManifest {
  fonts: string[];
  contract: number;
  permissions?: string[];
  hostApi?: string;
}

export function emitBundleAssets(
  emitter: AssetEmitter,
  { fonts, contract, permissions, hostApi }: BundleManifest,
  root: string,
  diagnostics: string[],
): void {
  const files = fonts.map((font) => {
    const fileName = `${FONTS_DIR}/${basename(font)}`;
    emitter.emitFile({ type: "asset", fileName, source: readFileSync(resolve(root, font)) });
    return fileName;
  });
  const manifest = {
    version: MANIFEST_VERSION,
    entry: APP_FILE,
    contract,
    fonts: files,
    ...(permissions && { permissions }),
    ...(hostApi && { host: hostApi }),
    ...(diagnostics.length > 0 && { diagnostics }),
  };
  const source = JSON.stringify(manifest, null, 2) + "\n";
  emitter.emitFile({ type: "asset", fileName: MANIFEST_FILE, source });
}
