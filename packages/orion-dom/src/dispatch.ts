import { OrionElement } from "./element.ts";
import type { EventWrapper, OrionEvent } from "./event-types.ts";
import { findNode } from "./node-registry.ts";
import type { OrionNode } from "./node.ts";

let wrapEvent: EventWrapper = (run) => run();

export function setEventWrapper(wrapper: EventWrapper): void {
  wrapEvent = wrapper;
}

function propagate(event: OrionEvent, isStopped: () => boolean): void {
  for (let n: OrionNode | null = event.target; n; n = n.parentNode) {
    if (isStopped()) return;
    if (!(n instanceof OrionElement)) continue;
    event.currentTarget = n;
    for (const fn of n.listenersFor(event.type)) fn.call(n, event);
  }
}

export function dispatch(id: number, type: string, x: number, y: number): void {
  const target = findNode(id);
  if (!target) return;
  let stopped = false;
  const event: OrionEvent = {
    type,
    target,
    currentTarget: null,
    clientX: x,
    clientY: y,
    defaultPrevented: false,
    stopPropagation: () => {
      stopped = true;
    },
    preventDefault: () => {
      event.defaultPrevented = true;
    },
  };
  wrapEvent(() => propagate(event, () => stopped), type);
}
