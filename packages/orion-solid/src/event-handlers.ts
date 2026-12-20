import type { OrionElement, OrionEvent } from "@adoriona/orion-dom";

type Handler = (event: OrionEvent) => void;

export function setEventHandler(
  el: OrionElement,
  event: string,
  value: unknown,
  previous: unknown,
): void {
  if (typeof previous === "function") el.removeEventListener(event, previous as Handler);
  if (typeof value === "function") el.addEventListener(event, value as Handler);
}
