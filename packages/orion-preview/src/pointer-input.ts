import type { OrionPreview } from "../wasm/orion_wasm.js";
import { bridgeGlobals, DISPATCH_GLOBAL } from "./bridge.ts";

type CoreEvent = [id: number, type: string, x: number, y: number, value: string | null];

const WHEEL_LINE_PX = 40;
const TOUCH = "touch";
const NO_BROWSER_GESTURES = "none";

function wheelScale(e: WheelEvent, canvas: HTMLCanvasElement): number {
  if (e.deltaMode === WheelEvent.DOM_DELTA_LINE) return WHEEL_LINE_PX;
  if (e.deltaMode === WheelEvent.DOM_DELTA_PAGE) return canvas.clientHeight;
  return 1;
}

export function dispatchAll(json: string): void {
  for (const [id, type, x, y, value] of JSON.parse(json) as CoreEvent[]) {
    bridgeGlobals[DISPATCH_GLOBAL]?.(id, type, x, y, value ?? undefined);
  }
}

const isTouch = (e: PointerEvent): boolean => e.pointerType === TOUCH;

export function forwardPointerInput(canvas: HTMLCanvasElement, preview: OrionPreview): void {
  canvas.style.touchAction = NO_BROWSER_GESTURES;
  canvas.addEventListener("pointermove", (e) => {
    if (isTouch(e)) dispatchAll(preview.touch_move(e.pointerId, e.offsetX, e.offsetY));
    else dispatchAll(preview.pointer_move(e.offsetX, e.offsetY));
  });
  canvas.addEventListener("pointerdown", (e) => {
    canvas.setPointerCapture(e.pointerId);
    if (isTouch(e)) dispatchAll(preview.touch_start(e.pointerId, e.offsetX, e.offsetY));
    else dispatchAll(preview.pointer_down(e.offsetX, e.offsetY));
  });
  canvas.addEventListener("pointerup", (e) => {
    if (isTouch(e)) dispatchAll(preview.touch_end(e.pointerId, e.offsetX, e.offsetY));
    else dispatchAll(preview.pointer_up(e.offsetX, e.offsetY));
  });
  canvas.addEventListener("pointercancel", (e) => {
    if (isTouch(e)) preview.touch_cancel(e.pointerId);
  });
  canvas.addEventListener(
    "wheel",
    (e) => {
      const scale = wheelScale(e, canvas);
      if (preview.scroll_by(e.offsetX, e.offsetY, e.deltaX * scale, e.deltaY * scale)) {
        e.preventDefault();
      }
    },
    { passive: false },
  );
}
