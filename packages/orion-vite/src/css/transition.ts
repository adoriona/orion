import { ALL_PROPERTIES, ANIMATABLE, EASE, NONE } from "./contract.ts";
import { fail } from "./lint-error.ts";
import { transitionItemArity, unsupportedTransition } from "./messages.ts";
import { splitTopLevel } from "./parse-function.ts";
import { splitValue } from "./split-value.ts";
import { isTime, parseDuration, parseEasing, parseTime } from "./timing.ts";
import type { Expander, Value } from "./types.ts";

const LONGHANDS = {
  property: "transition-property",
  duration: "transition-duration",
  easing: "transition-timing-function",
  delay: "transition-delay",
};
function parseProperty(token: string): string {
  if (token === ALL_PROPERTIES || ANIMATABLE.includes(token)) return token;
  return fail(unsupportedTransition(token));
}

const list = (items: Value[]): Value => ({ list: items });

export const transitionProperty: Expander = ({ prop, tokens }) => {
  const raw = tokens.join(" ");
  if (raw === NONE) return [[prop, list([])]];
  return [[prop, list(splitTopLevel(raw).map(parseProperty))]];
};

interface TransitionItem {
  property: Value;
  duration: Value;
  easing: Value;
  delay: Value;
}

const ITEM_DEFAULTS = (): TransitionItem => ({
  property: ALL_PROPERTIES,
  duration: { ms: 0 },
  easing: { bezier: EASE },
  delay: { ms: 0 },
});

function transitionItem(item: string): TransitionItem {
  const out = ITEM_DEFAULTS();
  let times = 0;
  for (const token of splitValue(item)) {
    const easing = parseEasing(token);
    if (easing) out.easing = easing;
    else if (isTime(token)) {
      if (times === 0) out.duration = parseDuration(token);
      else if (times === 1) out.delay = parseTime(token);
      else fail(transitionItemArity(item));
      times++;
    } else out.property = parseProperty(token);
  }
  return out;
}

export const transition: Expander = ({ tokens }) => {
  const raw = tokens.join(" ");
  const none = raw === NONE;
  const items = none ? [ITEM_DEFAULTS()] : splitTopLevel(raw).map(transitionItem);
  const column = (key: keyof TransitionItem): Value => list(items.map((item) => item[key]));
  return [
    [LONGHANDS.property, none ? list([]) : column("property")],
    [LONGHANDS.duration, column("duration")],
    [LONGHANDS.easing, column("easing")],
    [LONGHANDS.delay, column("delay")],
  ];
};
