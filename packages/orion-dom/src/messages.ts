export const REFERENCE_NOT_A_CHILD = "insertBefore: reference node is not a child";
export const NODE_NOT_A_CHILD = "removeChild: node is not a child";

export const withLogPrefix = (message: string): string => `[orion] ${message}`;

export const unsupportedStyle = (name: string): string =>
  `inline style: ${name} is not supported; use a class from a CSS file`;
export const badStyleValue = (name: string, value: string): string =>
  `inline style: "${value}" is not a value for ${name}`;
