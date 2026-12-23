import { OrionElement } from "./element.ts";
import type { EventWrapper, OrionEvent } from "./event-types.ts";
import { findNode } from "./node-registry.ts";
import type { OrionNode } from "./node.ts";

/** As in the DOM, each element hears its own. */
const NOT_BUBBLING = new Set(["pointerenter", "pointerleave"]);

let wrapEvent: EventWrapper = (run) => run();

export function setEventWrapper(wrapper: EventWrapper): void {
  wrapEvent = wrapper;
}

/** Whether a listener heard it. */
function propagate(event: OrionEvent, isStopped: () => boolean): boolean {
  let heard = false;
  for (let n: OrionNode | null = event.target; n; n = n.parentNode) {
    if (isStopped()) break;
    if (!(n instanceof OrionElement)) continue;
    event.currentTarget = n;
    for (const fn of n.listenersFor(event.type)) {
      heard = true;
      fn.call(n, event);
    }
    if (NOT_BUBBLING.has(event.type)) break;
  }
  return heard;
}

/** Returns whether a listener heard it. `value` is the field's text after an edit by the core (`input` and `change` events). */
export function dispatch(id: number, type: string, x: number, y: number, value?: string): boolean {
  const target = findNode(id);
  if (!target) return false;
  if (value !== undefined && target instanceof OrionElement) target.syncValue(value);
  let stopped = false;
  let heard = false;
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
  wrapEvent(() => {
    heard = propagate(event, () => stopped);
  }, type);
  return heard;
}
