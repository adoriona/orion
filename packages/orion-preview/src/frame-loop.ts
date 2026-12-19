import type { OrionPreview } from "../wasm/orion_wasm.js";
import { bridgeGlobals, TAKE_OPS_GLOBAL } from "./bridge.ts";
import type { ShowError } from "./error-overlay.ts";
import { batchRejected } from "./messages.ts";

function applyPendingOps(preview: OrionPreview, showError: ShowError): void {
  const ops = bridgeGlobals[TAKE_OPS_GLOBAL]?.();
  if (!ops) return;
  try {
    preview.apply(ops);
  } catch (e) {
    showError(batchRejected(e));
  }
}

export function startFrameLoop(preview: OrionPreview, showError: ShowError): void {
  const frame = () => {
    applyPendingOps(preview, showError);
    preview.frame();
    requestAnimationFrame(frame);
  };
  requestAnimationFrame(frame);
}
