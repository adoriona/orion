import { bridgeGlobals, TAKE_OPS_GLOBAL } from "./bridge.ts";
import type { ShowError } from "./error-overlay.ts";
import { batchRejected } from "./messages.ts";

export interface FrameTarget {
  apply(ops: string): void;
  frame(): boolean;
}

function applyPendingOps(preview: FrameTarget, showError: ShowError): void {
  const ops = bridgeGlobals[TAKE_OPS_GLOBAL]?.();
  if (!ops) return;
  try {
    preview.apply(ops);
  } catch (e) {
    showError(batchRejected(e));
  }
}

export function startFrameLoop(preview: FrameTarget, showError: ShowError): void {
  const frame = () => {
    applyPendingOps(preview, showError);
    preview.frame();
    requestAnimationFrame(frame);
  };
  requestAnimationFrame(frame);
}
