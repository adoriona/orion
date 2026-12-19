import { fail } from "./lint-error.ts";
import { badColor, unsupportedColor } from "./messages.ts";
import { NAMED_COLORS } from "./named-colors.ts";
import type { Value } from "./types.ts";

const HEX = /^#([0-9a-f]{3,8})$/;
const HEX_LENGTHS = new Set([3, 4, 6, 8]);
const SHORT_HEX_MAX = 4;
const HEX_CHANNEL_OFFSETS = [0, 2, 4, 6];
const RGB_FUNCTION = /^rgba?\((.*)\)$/;
const RGB_SEPARATORS = /[\s,/]+/;
const MAX_CHANNEL = 255;

const percent = (p: string): number => Number(p.slice(0, -1)) / 100;
const channel = (p: string): number => (p.endsWith("%") ? percent(p) : Number(p) / MAX_CHANNEL);
const alpha = (p?: string): number => {
  if (p === undefined) return 1;
  return p.endsWith("%") ? percent(p) : Number(p);
};
const clamp = (x: number): number => Math.min(1, Math.max(0, x));

function parseHex(digits: string): Value {
  const full = digits.length <= SHORT_HEX_MAX ? [...digits].map((c) => c + c).join("") : digits;
  const color = HEX_CHANNEL_OFFSETS.map((i) =>
    i < full.length ? parseInt(full.slice(i, i + 2), 16) / MAX_CHANNEL : 1,
  );
  return { color };
}

function parseRgb(token: string, args: string): Value {
  const parts = args.split(RGB_SEPARATORS).filter(Boolean);
  if (parts.length < 3 || parts.length > 4) return fail(badColor(token));
  const color = [channel(parts[0]), channel(parts[1]), channel(parts[2]), alpha(parts[3])];
  if (color.some((x) => Number.isNaN(x))) return fail(badColor(token));
  return { color: color.map(clamp) };
}

export function parseColor(token: string): Value {
  const t = token.toLowerCase();
  const named = NAMED_COLORS.get(t);
  if (named) return { color: named };
  const hex = HEX.exec(t);
  if (hex && HEX_LENGTHS.has(hex[1].length)) return parseHex(hex[1]);
  const rgb = RGB_FUNCTION.exec(t);
  if (rgb) return parseRgb(token, rgb[1]);
  return fail(unsupportedColor(token));
}
