import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { basename, extname } from "node:path";

const PICTURE = /\.png$/i;
const PICTURES_DIR = "pictures";
const HASH_LENGTH = 8;
/** Game packages are strict about file names. */
const UNSAFE = /[^a-z\d]+/g;

interface AssetEmitter {
  emitFile(file: { type: "asset"; fileName: string; source: Uint8Array }): string;
}

/**
 * An imported PNG as a file of the bundle, named by a short path. Vite would write it inside
 * `app.js` as text, and that whole text would be the name the runtime looks the picture up by.
 */
export function loadPicture(emitter: AssetEmitter, id: string): string | undefined {
  if (!PICTURE.test(id)) return undefined;
  const source = readFileSync(id);
  const hash = createHash("sha256").update(source).digest("hex").slice(0, HASH_LENGTH);
  const name = basename(id, extname(id)).toLowerCase().replace(UNSAFE, "_");
  const fileName = `${PICTURES_DIR}/${name}_${hash}.png`;
  emitter.emitFile({ type: "asset", fileName, source });
  return `export default ${JSON.stringify(fileName)};`;
}
