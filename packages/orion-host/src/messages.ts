export const NO_HOST = "no host is connected: commands need the host bridge";

export const commandFailed = (name: string, reason: unknown): string =>
  `host command ${name} failed: ${String(reason)}`;

export const LIST_TYPE_SHAPE = "a list type is an array with exactly one item type";
export const SCHEMA_MISSING_MODULES = 'host schema has no "modules" object';

export const badType = (type: unknown): string =>
  `${JSON.stringify(type)} is not a type (use a type name, [type] or {field: type})`;
export const unknownType = (name: string): string =>
  `unknown type "${name}" (number, string, boolean, with ? for null)`;
export const wrongValue = (path: string, value: unknown): string =>
  `${path}: ${JSON.stringify(value)} does not match the schema`;
export const unknownField = (path: string, field: string): string =>
  `${path}: field "${field}" is not in the schema`;
export const schemaVersion = (found: unknown): string =>
  `host schema version ${String(found)} is not supported (expected 0)`;
export const unknownState = (key: string): string => `state key "${key}" is not in the host schema`;
export const unknownEvent = (name: string): string => `event "${name}" is not in the host schema`;
export const unknownCommand = (name: string): string =>
  `command "${name}" is not in the host schema`;
export const noMockHandler = (name: string): string =>
  `command "${name}" has no handler in the mocks`;
export const unknownMockModule = (module: string): string =>
  `mock for module "${module}" does not match any module in the host schema`;
