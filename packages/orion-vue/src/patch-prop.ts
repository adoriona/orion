import type { ComponentInternalInstance } from "@vue/runtime-core";
import type { OrionElement } from "@adoriona/orion-dom";
import { setEventHandler } from "./event-handlers.ts";
import { INLINE_STYLE_UNSUPPORTED, unsupportedEventProp } from "./messages.ts";
import { EVENT_PROP, EVENT_PROPS, STYLE_PROP } from "./prop-names.ts";
import { warnOnce } from "./warn-once.ts";

const isUnset = (value: unknown): boolean =>
  value === null || value === undefined || value === false;

export function patchProp(
  el: OrionElement,
  key: string,
  _previous: unknown,
  next: unknown,
  _namespace?: unknown,
  instance?: ComponentInternalInstance | null,
): void {
  const event = EVENT_PROPS[key];
  if (event) return setEventHandler(el, event, next, instance ?? null);
  if (EVENT_PROP.test(key)) return warnOnce(unsupportedEventProp(key));
  if (key === STYLE_PROP) {
    if (!isUnset(next)) warnOnce(INLINE_STYLE_UNSUPPORTED);
    return;
  }
  if (isUnset(next)) el.removeAttribute(key);
  else el.setAttribute(key, next === true ? "" : String(next));
}
