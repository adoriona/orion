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
/** Keys a focused `<input>` edits with; the rest still move focus. */
const EDIT_KEYS = new Set([
  "Backspace",
  "Delete",
  "ArrowLeft",
  "ArrowRight",
  "Home",
  "End",
  "Enter",
]);
const PRINTABLE_LENGTH = 1;
const TAB = "Tab";
const NEXT = "next";
const PREVIOUS = "previous";

function actionFor(e: KeyboardEvent): string | undefined {
  if (e.key === TAB) return e.shiftKey ? PREVIOUS : NEXT;
  return KEY_ACTIONS[e.key];
}

const typed = (e: KeyboardEvent): boolean =>
  [...e.key].length === PRINTABLE_LENGTH && !e.ctrlKey && !e.metaKey && !e.altKey;

function editField(e: KeyboardEvent, preview: OrionPreview): boolean {
  if (preview.text_input_rect().length === 0) return false;
  if (EDIT_KEYS.has(e.key)) dispatchAll(preview.key(e.key));
  else if (typed(e)) dispatchAll(preview.text_input(e.key));
  else return false;
  e.preventDefault();
  return true;
}

export function forwardKeyInput(target: Window, preview: OrionPreview): void {
  target.addEventListener("keydown", (e) => {
    if (editField(e, preview)) return;
    const action = actionFor(e);
    if (!action || (e.repeat && SINGLE_PRESS.has(action))) return;
    e.preventDefault();
    dispatchAll(preview.action(action));
  });
}
