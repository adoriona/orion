import type { OrionPreview } from "../wasm/orion_wasm.js";

export const pixelRatio = (): number => window.devicePixelRatio || 1;

export function fitCanvas(canvas: HTMLCanvasElement): number {
  const dpr = pixelRatio();
  canvas.width = Math.max(1, Math.round(canvas.clientWidth * dpr));
  canvas.height = Math.max(1, Math.round(canvas.clientHeight * dpr));
  return dpr;
}

export function trackCanvasSize(canvas: HTMLCanvasElement, preview: OrionPreview): void {
  new ResizeObserver(() => {
    const dpr = fitCanvas(canvas);
    preview.resize(canvas.width, canvas.height, dpr);
  }).observe(canvas);
}
