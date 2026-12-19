import type { OrionPreview } from "../wasm/orion_wasm.js";

export async function loadFonts(preview: OrionPreview, urls: string[]): Promise<void> {
  for (const url of urls) {
    const bytes = new Uint8Array(await (await fetch(url)).arrayBuffer());
    preview.add_font(bytes);
  }
}
