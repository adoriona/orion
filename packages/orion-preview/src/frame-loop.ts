import { bridgeGlobals, TAKE_OPS_GLOBAL } from "./bridge.ts";
import type { ShowError } from "./error-overlay.ts";
import { batchRejected } from "./messages.ts";
import { dispatchAll } from "./pointer-input.ts";

export interface FrameTarget {
  apply(ops: string): void;
  frame(): boolean;
  take_events?(): string;
  advance?(dtMs: number): void;
}

function applyPendingOps(preview: FrameTarget, showError: ShowError): void {
  const ops = bridgeGlobals[TAKE_OPS_GLOBAL]?.();
  if (!ops) return;
  try {
    preview.apply(ops);
    if (preview.take_events) dispatchAll(preview.take_events());
  } catch (e) {
    showError(batchRejected(e));
  }
}

export function startFrameLoop(preview: FrameTarget, showError: ShowError): void {
  let last: number | undefined;
  const frame = (now: number) => {
    applyPendingOps(preview, showError);
    preview.advance?.(last === undefined ? 0 : now - last);
    last = now;
    preview.frame();
    requestAnimationFrame(frame);
  };
  requestAnimationFrame(frame);
}
