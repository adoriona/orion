const LOG_PREFIX = "[orion]";

export const withLogPrefix = (message: string): string => `${LOG_PREFIX} ${message}`;

export const unsupportedEventProp = (key: string): string =>
  `event prop ${key} is not supported yet`;

export const INLINE_STYLE_UNSUPPORTED =
  "inline style is not supported; use classes from a CSS file";
