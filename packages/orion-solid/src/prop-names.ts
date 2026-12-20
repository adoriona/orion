export const IGNORED_PROPS = new Set(["children", "ref"]);

export const EVENT_PROPS: Record<string, string> = {
  onClick: "click",
  onPointerDown: "pointerdown",
  onPointerUp: "pointerup",
};

export const EVENT_PROP = /^on[A-Z:]/;
export const STYLE_PROP = "style";

export const ATTRIBUTE_NAMES: Record<string, string> = {
  className: "class",
};
