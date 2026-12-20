type JsonObject = Record<string, unknown>;

export const isObject = (value: unknown): value is JsonObject =>
  typeof value === "object" && value !== null && !Array.isArray(value);

export const field = (json: unknown, key: string): unknown =>
  isObject(json) ? json[key] : undefined;

export const listOrEmpty = (value: unknown): unknown[] => (Array.isArray(value) ? value : []);

export const textOrNone = (value: unknown): string | undefined =>
  typeof value === "string" ? value : undefined;

export const unsignedInteger = (value: unknown): number | undefined =>
  typeof value === "number" && Number.isInteger(value) && value >= 0 ? value : undefined;
