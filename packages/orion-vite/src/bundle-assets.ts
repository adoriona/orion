import { readFileSync } from "node:fs";
import { basename, resolve } from "node:path";
import { APP_FILE } from "./build-config.ts";
import type { BundleFont } from "./fonts.ts";

const MANIFEST_FILE = "orion.json";
const MANIFEST_VERSION = 0;
const FONTS_DIR = "fonts";
/** Before this contract a runtime takes only file names. */
const NAMED_FONTS_SINCE = 3;

interface AssetEmitter {
  emitFile(file: { type: "asset"; fileName: string; source: string | Uint8Array }): string;
}

export interface BundleManifest {
  fonts: BundleFont[];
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
  const files = fonts.map(({ file, family, weight }) => {
    const fileName = `${FONTS_DIR}/${basename(file)}`;
    emitter.emitFile({ type: "asset", fileName, source: readFileSync(resolve(root, file)) });
    return contract < NAMED_FONTS_SINCE ? fileName : { file: fileName, family, weight };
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
