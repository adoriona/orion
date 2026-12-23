import { AUTO, type CoreValue, keywordOf, partText, textOf } from "./core-value.ts";
import { fontFamilyText } from "./fonts.ts";
import { AUTO_LENGTH, KEYWORDS, UNKNOWN_KEYWORD } from "./keywords.ts";
import type { ValueKind } from "./properties.ts";

export interface ValueContext {
  property: string;
  fontSize: number;
  /** The families of the bundle, in order. */
  fontFamilies: readonly string[];
}

type Convert = (value: CoreValue, context: ValueContext) => string | undefined;

const CHANNEL_MAX = 255;
const RGB_CHANNELS = 3;
const FULL_OPACITY = 1;
const PERCENT_SCALE = 100;

const px = (amount: number): string => `${amount}px`;
const em = (amount: number): string => `${amount}em`;
const percent = (amount: number): string => `${amount}%`;
const clamp = (x: number, min: number, max: number): number => Math.min(max, Math.max(min, x));

function absolute(value: CoreValue): string | undefined {
  if (value.kind === "px") return px(value.amount);
  if (value.kind === "em") return em(value.amount);
  if (value.kind === "number" && value.amount === 0) return "0";
  return undefined;
}

function pixels(value: CoreValue, fontSize: number): number | undefined {
  if (value.kind === "px" || value.kind === "number") return value.amount;
  return value.kind === "em" ? value.amount * fontSize : undefined;
}

const lengthPercentage: Convert = (value) =>
  value.kind === "pct" ? percent(value.amount) : absolute(value);

const lengthPercentageAuto: Convert = (value, context) =>
  value.kind === "auto"
    ? (AUTO_LENGTH.get(context.property) ?? AUTO)
    : lengthPercentage(value, context);

const radius: Convert = (value) => {
  if (value.kind === "em") return em(value.amount);
  return value.kind === "px" || value.kind === "number" ? px(value.amount) : undefined;
};

const factor: Convert = (value, { fontSize }) => {
  const amount = pixels(value, fontSize);
  return amount === undefined ? undefined : String(amount);
};

const opacity: Convert = (value, { fontSize }) =>
  String(clamp(pixels(value, fontSize) ?? FULL_OPACITY, 0, FULL_OPACITY));

const color: Convert = (value) => {
  if (value.kind !== "color") return undefined;
  const rgb = value.rgba.slice(0, RGB_CHANNELS).map((c) => Math.round(c * CHANNEL_MAX));
  return `rgba(${[...rgb, value.rgba[RGB_CHANNELS]].join(", ")})`;
};

const fontSize: Convert = (value) => {
  if (value.kind === "number") return px(value.amount);
  return value.kind === "pct" ? percent(value.amount) : absolute(value);
};

const fontFamily: Convert = (value, { fontFamilies }) =>
  value.kind === "list" ? fontFamilyText(value.items.map(keywordOf), fontFamilies) : undefined;

const lineHeight: Convert = (value, context) => {
  if (value.kind === "number" || value.kind === "em") return String(value.amount);
  return value.kind === "px" ? String(value.amount / context.fontSize) : undefined;
};

const keyword: Convert = (value, { property }) =>
  KEYWORDS.get(property)?.get(keywordOf(value)) ?? UNKNOWN_KEYWORD.get(property);

const motion: Convert = (value) => textOf(value);

const image: Convert = (value) =>
  value.kind === "url" ? `url(${JSON.stringify(value.url)})` : textOf(value);

/** Four sides, then keywords, with spaces between them. */
const sides: Convert = (value) =>
  value.kind === "list" ? value.items.map(partText).join(" ") : partText(value);

const CONVERTERS: Record<ValueKind, Convert> = {
  keyword,
  dimension: lengthPercentageAuto,
  lengthPercentageAuto,
  lengthPercentage,
  radius,
  factor,
  opacity,
  color,
  fontSize,
  fontFamily,
  lineHeight,
  motion,
  image,
  sides,
};

export const cssValue = (kind: ValueKind, value: CoreValue, context: ValueContext) =>
  CONVERTERS[kind](value, context);

export function fontSizePixels(value: CoreValue, parentSize: number): number | undefined {
  if (value.kind === "px" || value.kind === "number") return value.amount;
  if (value.kind === "em") return value.amount * parentSize;
  return value.kind === "pct" ? (value.amount / PERCENT_SCALE) * parentSize : undefined;
}
