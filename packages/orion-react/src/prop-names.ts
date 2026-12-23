export const IGNORED_PROPS = new Set(["children", "key", "ref"]);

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
  // React fires onChange on every keystroke, like its DOM renderer.
  onChange: "input",
};

export const EVENT_PROP_PREFIX = "on";
export const STYLE_PROP = "style";

export const ATTRIBUTE_NAMES: Record<string, string> = {
  className: "class",
  tabIndex: "tabindex",
  autoFocus: "autofocus",
};

export const HIDDEN_ATTRIBUTE = "data-orion-hidden";
