import type { OrionPreview } from "../wasm/orion_wasm.js";
import { dispatchAll } from "./pointer-input.ts";

const KEY_ACTIONS: Record<string, string> = {
  ArrowUp: "up",
  ArrowDown: "down",
  ArrowLeft: "left",
  ArrowRight: "right",
  Enter: "activate",
  " ": "activate",
  Escape: "cancel",
};
const SINGLE_PRESS = new Set(["activate", "cancel"]);
const TAB = "Tab";
const NEXT = "next";
const PREVIOUS = "previous";

function actionFor(e: KeyboardEvent): string | undefined {
  if (e.key === TAB) return e.shiftKey ? PREVIOUS : NEXT;
  return KEY_ACTIONS[e.key];
}

export function forwardKeyInput(target: Window, preview: OrionPreview): void {
  target.addEventListener("keydown", (e) => {
    const action = actionFor(e);
    if (!action || (e.repeat && SINGLE_PRESS.has(action))) return;
    e.preventDefault();
    dispatchAll(preview.action(action));
  });
}
