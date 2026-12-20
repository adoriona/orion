import {
  callWithAsyncErrorHandling,
  type ComponentInternalInstance,
  ErrorCodes,
} from "@vue/runtime-core";
import type { OrionElement, OrionEvent } from "@adoriona/orion-dom";

type Handler = (event: OrionEvent) => unknown;

interface Invoker {
  (event: OrionEvent): void;
  value: Handler | Handler[];
}

const invokers = new WeakMap<OrionElement, Map<string, Invoker>>();

function createInvoker(value: Invoker["value"], instance: ComponentInternalInstance | null) {
  const invoker: Invoker = (event) => {
    callWithAsyncErrorHandling(invoker.value, instance, ErrorCodes.NATIVE_EVENT_HANDLER, [event]);
  };
  invoker.value = value;
  return invoker;
}

const isHandler = (value: unknown): value is Invoker["value"] =>
  typeof value === "function" || Array.isArray(value);

export function setEventHandler(
  el: OrionElement,
  event: string,
  value: unknown,
  instance: ComponentInternalInstance | null,
): void {
  let map = invokers.get(el);
  if (!map) invokers.set(el, (map = new Map()));
  const existing = map.get(event);
  if (existing && isHandler(value)) {
    existing.value = value;
    return;
  }
  if (existing) {
    el.removeEventListener(event, existing);
    map.delete(event);
  }
  if (!isHandler(value)) return;
  const invoker = createInvoker(value, instance);
  map.set(event, invoker);
  el.addEventListener(event, invoker);
}
