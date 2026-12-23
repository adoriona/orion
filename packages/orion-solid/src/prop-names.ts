export const IGNORED_PROPS = new Set(["children", "ref"]);

export const EVENT_PROPS: Record<string, string> = {
  onClick: "click",
  onPointerEnter: "pointerenter",
  onPointerLeave: "pointerleave",
  onPointerDown: "pointerdown",
  onPointerUp: "pointerup",
  onFocus: "focus",
  onBlur: "blur",
  onCancel: "cancel",
  onInput: "input",
  onChange: "change",
};

export const EVENT_PROP = /^on[A-Z:]/;
export const STYLE_PROP = "style";

export const ATTRIBUTE_NAMES: Record<string, string> = {
  className: "class",
};
