import type { OrionElement } from "@adoriona/orion-dom";
import { setEventHandler } from "./event-handlers.ts";
import { INLINE_STYLE_UNSUPPORTED, unsupportedEventProp } from "./messages.ts";
import {
  ATTRIBUTE_NAMES,
  EVENT_PROP_PREFIX,
  EVENT_PROPS,
  IGNORED_PROPS,
  STYLE_PROP,
} from "./prop-names.ts";
import { warnOnce } from "./warn-once.ts";

/** Like React DOM, `aria-*` booleans are written as "true" / "false" instead of present / absent. */
const ARIA_PREFIX = "aria-";

const isUnset = (value: unknown): boolean =>
  value === null || value === undefined || value === false;

function setAttributeProp(el: OrionElement, key: string, value: unknown, previous: unknown): void {
  const name = ATTRIBUTE_NAMES[key] ?? key;
  if (name.startsWith(ARIA_PREFIX) && typeof value === "boolean")
    el.setAttribute(name, String(value));
  else if (!isUnset(value)) el.setAttribute(name, value === true ? "" : String(value));
  else if (!isUnset(previous)) el.removeAttribute(name);
}

export function setProp(el: OrionElement, key: string, value: unknown, previous: unknown): void {
  if (IGNORED_PROPS.has(key)) return;
  const event = EVENT_PROPS[key];
  if (event) return setEventHandler(el, event, value);
  if (key.startsWith(EVENT_PROP_PREFIX)) return warnOnce(unsupportedEventProp(key));
  if (key === STYLE_PROP) {
    if (value !== null && value !== undefined) warnOnce(INLINE_STYLE_UNSUPPORTED);
    return;
  }
  setAttributeProp(el, key, value, previous);
}
