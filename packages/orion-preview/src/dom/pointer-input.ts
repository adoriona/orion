import { bridgeGlobals, DISPATCH_GLOBAL } from "../bridge.ts";

export interface PointerTarget {
  idOf(target: Node | null): number | undefined;
  pointerStateChanged(): void;
}

const DISPATCHED_EVENTS = ["pointerdown", "pointerup", "click"] as const;
const POINTER_STATE_EVENTS = [
  "pointerover",
  "pointerout",
  "pointerdown",
  "pointerup",
  "focusin",
  "focusout",
] as const;

const FIELD_EVENTS = ["input", "change"] as const;

export function forwardDomPointerInput(root: HTMLElement, target: PointerTarget): void {
  for (const type of DISPATCHED_EVENTS) {
    root.addEventListener(type, (event) => {
      const id = target.idOf(event.target as Node | null);
      if (id === undefined) return;
      const box = root.getBoundingClientRect();
      bridgeGlobals[DISPATCH_GLOBAL]?.(id, type, event.clientX - box.left, event.clientY - box.top);
    });
  }
  for (const type of FIELD_EVENTS) {
    root.addEventListener(type, (event) => {
      const field = event.target;
      const id = target.idOf(field as Node | null);
      if (id === undefined || !(field instanceof HTMLInputElement)) return;
      bridgeGlobals[DISPATCH_GLOBAL]?.(id, type, 0, 0, field.value);
    });
  }
  for (const type of POINTER_STATE_EVENTS) {
    root.addEventListener(type, () => target.pointerStateChanged());
  }
}
