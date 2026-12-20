import { badValue } from "../messages.ts";
import { isObject } from "./json-fields.ts";

export const AUTO = "auto";
const OPAQUE_BLACK = [0, 0, 0, 1];
const LENGTH_UNITS = ["px", "pct", "em"] as const;

export type CoreValue =
  | { kind: "px" | "pct" | "em" | "number"; amount: number }
  | { kind: "auto" }
  | { kind: "keyword"; keyword: string }
  | { kind: "color"; rgba: number[] };

function parseColor(channels: unknown[]): CoreValue {
  const rgba = OPAQUE_BLACK.map((fallback, i) => {
    if (i >= channels.length) return fallback;
    return typeof channels[i] === "number" ? channels[i] : 0;
  });
  return { kind: "color", rgba };
}

function parseObject(map: Record<string, unknown>, property: string): CoreValue {
  if (Array.isArray(map.color)) return parseColor(map.color);
  const unit = LENGTH_UNITS.find((key) => typeof map[key] === "number");
  if (!unit) throw new Error(badValue(property));
  return { kind: unit, amount: map[unit] as number };
}

export function parseCoreValue(json: unknown, property: string): CoreValue {
  if (typeof json === "number") return { kind: "number", amount: json };
  if (json === AUTO) return { kind: "auto" };
  if (typeof json === "string") return { kind: "keyword", keyword: json };
  if (isObject(json)) return parseObject(json, property);
  throw new Error(badValue(property));
}

export function keywordOf(value: CoreValue): string {
  if (value.kind === "keyword") return value.keyword;
  return value.kind === "auto" ? AUTO : "";
}
