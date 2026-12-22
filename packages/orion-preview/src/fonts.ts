import type { OrionPreview } from "../wasm/orion_wasm.js";
import type { PreviewFont } from "./start-options.ts";

export async function loadFonts(preview: OrionPreview, fonts: PreviewFont[]): Promise<void> {
  for (const { url, family, weight } of fonts) {
    const bytes = new Uint8Array(await (await fetch(url)).arrayBuffer());
    preview.add_font(bytes, family, weight);
  }
}
