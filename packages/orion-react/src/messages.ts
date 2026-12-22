const LOG_PREFIX = "[orion]";

export const withLogPrefix = (message: string): string => `${LOG_PREFIX} ${message}`;

export const unsupportedEventProp = (key: string): string =>
  `event prop ${key} is not supported yet`;

export const UNCAUGHT_ERROR = "uncaught error";
export const CAUGHT_ERROR = "caught error";
export const RECOVERABLE_ERROR = "recoverable error";

export const errorLabel = (kind: string): string => `${LOG_PREFIX} ${kind}:`;
