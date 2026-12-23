import { badValue } from "../messages.ts";
import { isObject } from "./json-fields.ts";

export const AUTO = "auto";
const OPAQUE_BLACK = [0, 0, 0, 1];
const LENGTH_UNITS = ["px", "pct", "em", "fr"] as const;

export type CoreValue =
  | { kind: "px" | "pct" | "em" | "fr" | "number"; amount: number }
  | { kind: "auto" }
  | { kind: "keyword"; keyword: string }
  | { kind: "color"; rgba: number[] }
  | { kind: "text"; text: string }
  | { kind: "url"; url: string }
  | { kind: "call"; name: string; args: CoreValue[] }
  | { kind: "list"; items: CoreValue[] };

const LIST_SEPARATOR = ", ";
const UNIT_SUFFIX = { px: "px", pct: "%", em: "em", fr: "fr", number: "" } as const;

const SPAN = "span";
const ROTATE = "rotate";

/** The parts of a value with spaces between them, as grid tracks and box sides are written. */
export const spacedText = (value: CoreValue): string =>
  value.kind === "list" ? value.items.map(partText).join(" ") : partText(value);

function callText(name: string, args: string[]): string {
  if (name === SPAN) return `${name} ${args.join(" ")}`;
  return `${name}(${args.join(LIST_SEPARATOR)}${name === ROTATE ? "deg" : ""})`;
}

/** CSS text of a list, time, easing or translate value; the browser animates it in DOM mode. */
export function partText(value: CoreValue): string {
  if (value.kind === "text") return value.text;
  if (value.kind === "list") return value.items.map(partText).join(LIST_SEPARATOR);
  if (value.kind === "call") return callText(value.name, value.args.map(spacedText));
  if (value.kind in UNIT_SUFFIX && "amount" in value)
    return `${value.amount}${UNIT_SUFFIX[value.kind]}`;
  return keywordOf(value);
}

const text = (items: unknown[], property: string): string[] =>
  items.map((item) => partText(parseCoreValue(item, property)));

function parseMotion(map: Record<string, unknown>, property: string): CoreValue | undefined {
  if (Array.isArray(map.list))
    return { kind: "list", items: map.list.map((item) => parseCoreValue(item, property)) };
  if (Array.isArray(map.call)) {
    const [name, ...args] = map.call;
    return {
      kind: "call",
      name: String(name),
      args: args.map((arg) => parseCoreValue(arg, property)),
    };
  }
  if (typeof map.ms === "number") return { kind: "text", text: `${map.ms}ms` };
  if (Array.isArray(map.bezier))
    return { kind: "text", text: `cubic-bezier(${map.bezier.join(LIST_SEPARATOR)})` };
  if (Array.isArray(map.translate)) {
    return {
      kind: "text",
      text: `translate(${text(map.translate, property).join(LIST_SEPARATOR)})`,
    };
  }
  if (Array.isArray(map.view_box)) return { kind: "text", text: viewBoxText(map.view_box) };
  return undefined;
}

const viewBoxText = (sides: [px: number, pct: number][]): string =>
  `xywh(${sides.map(([px, pct]) => `calc(${px}px + ${pct}%)`).join(" ")})`;

function parseColor(channels: unknown[]): CoreValue {
  const rgba = OPAQUE_BLACK.map((fallback, i) => {
    if (i >= channels.length) return fallback;
    return typeof channels[i] === "number" ? channels[i] : 0;
  });
  return { kind: "color", rgba };
}

function parseObject(map: Record<string, unknown>, property: string): CoreValue {
  if (Array.isArray(map.color)) return parseColor(map.color);
  if (typeof map.url === "string") return { kind: "url", url: map.url };
  const motion = parseMotion(map, property);
  if (motion) return motion;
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

export const textOf = (value: CoreValue): string | undefined =>
  value.kind === "text" || value.kind === "list" ? partText(value) : keywordOf(value) || undefined;

export function keywordOf(value: CoreValue): string {
  if (value.kind === "keyword") return value.keyword;
  return value.kind === "auto" ? AUTO : "";
}
