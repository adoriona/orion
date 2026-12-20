import {
  badType,
  LIST_TYPE_SHAPE,
  SCHEMA_MISSING_MODULES,
  schemaVersion,
  unknownField,
  unknownType,
  wrongValue,
} from "./messages.ts";

export const SCHEMA_VERSION = 0;
const NULLABLE_SUFFIX = "?";
const KEY_SEPARATOR = ".";

export type Check = (value: unknown, path: string) => void;

export interface CommandCheck {
  args: Check;
  result: Check;
}

export interface SchemaChecks {
  state: Map<string, Check>;
  events: Map<string, Check>;
  commands: Map<string, CommandCheck>;
}

const PRIMITIVES = new Map<string, (value: unknown) => boolean>([
  ["number", (value) => typeof value === "number"],
  ["string", (value) => typeof value === "string"],
  ["boolean", (value) => typeof value === "boolean"],
]);

function fail(path: string, value: unknown): never {
  throw new Error(wrongValue(path, value));
}

function nameCheck(name: string): Check {
  if (name.endsWith(NULLABLE_SUFFIX)) {
    const inner = nameCheck(name.slice(0, -NULLABLE_SUFFIX.length));
    return (value, path) => (value === null ? undefined : inner(value, path));
  }
  const fits = PRIMITIVES.get(name);
  if (!fits) throw new Error(unknownType(name));
  return (value, path) => (fits(value) ? undefined : fail(path, value));
}

function listCheck(items: unknown[]): Check {
  if (items.length !== 1) throw new Error(LIST_TYPE_SHAPE);
  const item = typeCheck(items[0]);
  return (value, path) => {
    if (!Array.isArray(value)) fail(path, value);
    value.forEach((entry, index) => item(entry, `${path}[${index}]`));
  };
}

function objectCheck(fields: Record<string, unknown>): Check {
  const checks = new Map(Object.entries(fields).map(([key, type]) => [key, typeCheck(type)]));
  return (value, path) => {
    if (typeof value !== "object" || value === null || Array.isArray(value)) fail(path, value);
    const object = value as Record<string, unknown>;
    const extra = Object.keys(object).find((key) => !checks.has(key));
    if (extra !== undefined) throw new Error(unknownField(path, extra));
    for (const [key, check] of checks) check(object[key] ?? null, `${path}.${key}`);
  };
}

export function typeCheck(type: unknown): Check {
  if (typeof type === "string") return nameCheck(type);
  if (Array.isArray(type)) return listCheck(type);
  if (typeof type === "object" && type !== null)
    return objectCheck(type as Record<string, unknown>);
  throw new Error(badType(type));
}

type Sections = Record<string, Record<string, unknown> | undefined>;

function eachEntry(module: string, section: Record<string, unknown> | undefined) {
  return Object.entries(section ?? {}).map(([key, type]) => [module + KEY_SEPARATOR + key, type]);
}

export function schemaChecks(schema: { version?: unknown; modules?: unknown }): SchemaChecks {
  if (schema.version !== SCHEMA_VERSION) throw new Error(schemaVersion(schema.version));
  if (typeof schema.modules !== "object" || schema.modules === null) {
    throw new Error(SCHEMA_MISSING_MODULES);
  }
  const checks: SchemaChecks = { state: new Map(), events: new Map(), commands: new Map() };
  for (const [module, sections] of Object.entries(schema.modules as Record<string, Sections>)) {
    for (const [key, type] of eachEntry(module, sections.state)) {
      checks.state.set(key as string, typeCheck(type));
    }
    for (const [key, type] of eachEntry(module, sections.events)) {
      checks.events.set(key as string, typeCheck(type));
    }
    for (const [key, type] of eachEntry(module, sections.commands)) {
      const { args, result } = type as { args: unknown; result: unknown };
      checks.commands.set(key as string, { args: typeCheck(args), result: typeCheck(result) });
    }
  }
  return checks;
}
