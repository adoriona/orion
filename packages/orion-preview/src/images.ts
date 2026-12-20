import { imageFailed } from "./messages.ts";

export interface ImageTarget {
  set_image(src: string, width: number, height: number, rgba?: Uint8Array): number;
  missing_images(): string[];
}

/** `<img src="host:name">` is drawn by the game; the preview shows a flat stand-in. */
const HOST_IMAGE_PREFIX = "host:";
const HOST_PLACEHOLDER_SIZE = 64;
const HOST_PLACEHOLDER_RGBA = [72, 84, 112, 255];

const requested = new Set<string>();

function placeholder(): Uint8Array {
  const pixels = HOST_PLACEHOLDER_SIZE * HOST_PLACEHOLDER_SIZE;
  return Uint8Array.from({ length: pixels * 4 }, (_, i) => HOST_PLACEHOLDER_RGBA[i % 4]);
}

async function decode(src: string): Promise<ImageData> {
  const response = await fetch(src);
  if (!response.ok) throw new Error(`${response.status} ${response.statusText}`);
  const bitmap = await createImageBitmap(await response.blob(), {
    premultiplyAlpha: "none",
    colorSpaceConversion: "none",
  });
  const canvas = new OffscreenCanvas(bitmap.width, bitmap.height);
  const context = canvas.getContext("2d");
  if (!context) throw new Error("no 2d context");
  context.drawImage(bitmap, 0, 0);
  return context.getImageData(0, 0, bitmap.width, bitmap.height);
}

/** Fetches every picture the core waits for, once per src; failures are logged once. */
export function loadMissingImages(target: ImageTarget): void {
  for (const src of target.missing_images()) {
    if (requested.has(src)) continue;
    requested.add(src);
    if (src.startsWith(HOST_IMAGE_PREFIX)) {
      target.set_image(src, HOST_PLACEHOLDER_SIZE, HOST_PLACEHOLDER_SIZE, placeholder());
      continue;
    }
    decode(src)
      .then((image) => {
        const rgba = new Uint8Array(image.data.buffer);
        target.set_image(src, image.width, image.height, rgba);
      })
      // oxlint-disable-next-line no-console -- a broken picture is reported once, like the native runtime
      .catch((e: unknown) => console.warn(imageFailed(src, e)));
  }
}
