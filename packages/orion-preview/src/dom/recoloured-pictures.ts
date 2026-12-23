import { imageFailed } from "../messages.ts";

async function recolour(url: string, rgba: readonly number[]): Promise<string> {
  const response = await fetch(url);
  const bitmap = await createImageBitmap(await response.blob());
  const canvas = document.createElement("canvas");
  canvas.width = bitmap.width;
  canvas.height = bitmap.height;
  const context = canvas.getContext("2d");
  if (!context) return url;
  context.drawImage(bitmap, 0, 0);
  const picture = context.getImageData(0, 0, canvas.width, canvas.height);
  const { data } = picture;
  data.forEach((channel, i) => (data[i] = channel * (rgba[i % rgba.length] ?? 1)));
  context.putImageData(picture, 0, 0);
  return canvas.toDataURL();
}

/** Copies of the frames in their tint: CSS has no way to multiply a `border-image`. */
export class RecolouredPictures {
  readonly #copies = new Map<string, string | undefined>();
  readonly #ready: () => void;

  constructor(ready: () => void) {
    this.#ready = ready;
  }

  get(url: string, rgba: readonly number[]): string | undefined {
    const key = `${rgba.join()} ${url}`;
    if (!this.#copies.has(key)) {
      this.#copies.set(key, undefined);
      this.#load(key, url, rgba).catch((error: unknown) =>
        // oxlint-disable-next-line no-console -- once per picture, like the native runtime
        console.warn(imageFailed(url, error)),
      );
    }
    return this.#copies.get(key);
  }

  async #load(key: string, url: string, rgba: readonly number[]): Promise<void> {
    this.#copies.set(key, await recolour(url, rgba));
    this.#ready();
  }
}
