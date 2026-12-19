import type { OrionPreview } from "../wasm/orion_wasm.js";
import { bridgeGlobals, DISPATCH_GLOBAL } from "./bridge.ts";

type CoreEvent = [id: number, type: string, x: number, y: number];

function dispatchAll(json: string): void {
  for (const [id, type, x, y] of JSON.parse(json) as CoreEvent[]) {
    bridgeGlobals[DISPATCH_GLOBAL]?.(id, type, x, y);
  }
}

export function forwardPointerInput(canvas: HTMLCanvasElement, preview: OrionPreview): void {
  canvas.addEventListener("pointermove", (e) =>
    dispatchAll(preview.pointer_move(e.offsetX, e.offsetY)),
  );
  canvas.addEventListener("pointerdown", (e) => {
    canvas.setPointerCapture(e.pointerId);
    dispatchAll(preview.pointer_down(e.offsetX, e.offsetY));
  });
  canvas.addEventListener("pointerup", (e) =>
    dispatchAll(preview.pointer_up(e.offsetX, e.offsetY)),
  );
}
