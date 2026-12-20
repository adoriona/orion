import type { OrionElement } from "@adoriona/orion-dom";
import { setEventHandler } from "./event-handlers.ts";
import { INLINE_STYLE_UNSUPPORTED, unsupportedEventProp } from "./messages.ts";
import {
  ATTRIBUTE_NAMES,
  EVENT_PROP,
  EVENT_PROPS,
  IGNORED_PROPS,
  STYLE_PROP,
} from "./prop-names.ts";
import { warnOnce } from "./warn-once.ts";

/** Like the browser renderer, `aria-*` booleans are written as "true" / "false". */
const ARIA_PREFIX = "aria-";

const isUnset = (value: unknown): boolean =>
  value === null || value === undefined || value === false;

export function setProperty(el: OrionElement, key: string, value: unknown, previous: unknown) {
  if (IGNORED_PROPS.has(key)) return;
  const event = EVENT_PROPS[key];
  if (event) return setEventHandler(el, event, value, previous);
  if (EVENT_PROP.test(key)) return warnOnce(unsupportedEventProp(key));
  if (key === STYLE_PROP) {
    if (!isUnset(value)) warnOnce(INLINE_STYLE_UNSUPPORTED);
    return;
  }
  const name = ATTRIBUTE_NAMES[key] ?? key;
  if (name.startsWith(ARIA_PREFIX) && typeof value === "boolean")
    el.setAttribute(name, String(value));
  else if (isUnset(value)) el.removeAttribute(name);
  else el.setAttribute(name, value === true ? "" : String(value));
}
