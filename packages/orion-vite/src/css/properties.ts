import { fontFamily, fontWeight } from "./fonts.ts";
import { KEYWORD_PROPERTIES } from "./keywords.ts";
import {
  borderRadius,
  color,
  display,
  keyword,
  length,
  lengthOrAuto,
  lineHeight,
  number,
  position,
} from "./longhands.ts";
import {
  background,
  border,
  borderStyle,
  borderWidth,
  flex,
  gap,
  inset,
  margin,
  overflow,
  padding,
} from "./shorthands.ts";
import {
  transform,
  transition,
  transitionDelay,
  transitionDuration,
  transitionProperty,
  transitionTimingFunction,
} from "./motion.ts";
import {
  borderImage,
  borderImageRepeat,
  borderImageSlice,
  borderImageSource,
  borderImageWidth,
  objectViewBox,
} from "./pictures.ts";
import type { Expander } from "./types.ts";

const LENGTH_OR_AUTO = [
  "width",
  "height",
  "min-width",
  "min-height",
  "max-width",
  "max-height",
  "margin-top",
  "margin-right",
  "margin-bottom",
  "margin-left",
  "top",
  "right",
  "bottom",
  "left",
  "flex-basis",
];

const LENGTH = [
  "padding-top",
  "padding-right",
  "padding-bottom",
  "padding-left",
  "row-gap",
  "column-gap",
  "font-size",
];

const COLOR = ["color", "background-color", "border-color", "-orion-tint"];
const NUMBER = ["flex-grow", "flex-shrink", "opacity"];

const every = (props: string[], expander: Expander): [string, Expander][] =>
  props.map((prop) => [prop, expander]);

export const PROPERTIES = new Map<string, Expander>([
  ...every(LENGTH_OR_AUTO, lengthOrAuto),
  ...every(LENGTH, length),
  ["border-radius", borderRadius],
  ...every(COLOR, color),
  ...[...KEYWORD_PROPERTIES].map(([prop, allowed]): [string, Expander] => [prop, keyword(allowed)]),
  ...every(NUMBER, number),
  ["display", display],
  ["position", position],
  ["font-family", fontFamily],
  ["font-weight", fontWeight],
  ["line-height", lineHeight],
  ["margin", margin],
  ["padding", padding],
  ["inset", inset],
  ["border-width", borderWidth],
  ["gap", gap],
  ["overflow", overflow],
  ["flex", flex],
  ["border-style", borderStyle],
  ["border", border],
  ["background", background],
  ["transition", transition],
  ["transition-property", transitionProperty],
  ["transition-duration", transitionDuration],
  ["transition-timing-function", transitionTimingFunction],
  ["transition-delay", transitionDelay],
  ["transform", transform],
  ["object-view-box", objectViewBox],
  ["border-image", borderImage],
  ["border-image-source", borderImageSource],
  ["border-image-slice", borderImageSlice],
  ["border-image-width", borderImageWidth],
  ["border-image-repeat", borderImageRepeat],
]);
