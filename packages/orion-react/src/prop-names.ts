export const IGNORED_PROPS = new Set(["children", "key", "ref"]);

export const EVENT_PROPS: Record<string, string> = {
  onClick: "click",
  onPointerDown: "pointerdown",
  onPointerUp: "pointerup",
};

export const EVENT_PROP_PREFIX = "on";
export const STYLE_PROP = "style";

export const ATTRIBUTE_NAMES: Record<string, string> = {
  className: "class",
};

export const HIDDEN_ATTRIBUTE = "data-orion-hidden";
