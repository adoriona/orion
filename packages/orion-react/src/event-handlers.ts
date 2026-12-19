import type { OrionElement } from "@adoriona/orion-dom";
import type { Handler } from "./types.ts";

const handlers = new WeakMap<OrionElement, Map<string, Handler>>();

export function setEventHandler(el: OrionElement, event: string, value: unknown): void {
  let map = handlers.get(el);
  if (!map) handlers.set(el, (map = new Map()));
  const old = map.get(event);
  if (old) el.removeEventListener(event, old);
  map.delete(event);
  if (typeof value !== "function") return;
  const fn = value as Handler;
  map.set(event, fn);
  el.addEventListener(event, fn);
}
