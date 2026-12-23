import {
  border,
  borderColor,
  borderSide,
  borderSideStyle,
  borderSideWidth,
  borderStyle,
  borderWidth,
} from "./borders.ts";
import { SIDES } from "./contract.ts";
import { fontFamily, fontWeight } from "./fonts.ts";
import { gridArea, gridAuto, gridAutoFlow, gridAxis, gridLine, gridTemplate } from "./grid.ts";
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
  zIndex,
} from "./longhands.ts";
import { background, flex, gap, inset, margin, overflow, padding, place } from "./shorthands.ts";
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

const COLOR = [
  "color",
  "background-color",
  ...SIDES.map((side) => `border-${side}-color`),
  "-orion-tint",
];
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
  ["border-color", borderColor],
  ...SIDES.flatMap((side): [string, Expander][] => [
    [`border-${side}`, borderSide(side)],
    [`border-${side}-width`, borderSideWidth],
    [`border-${side}-style`, borderSideStyle(side)],
  ]),
  ["z-index", zIndex],
  ...every(["grid-template-columns", "grid-template-rows"], gridTemplate),
  ...every(["grid-auto-columns", "grid-auto-rows"], gridAuto),
  ["grid-auto-flow", gridAutoFlow],
  ...every(["grid-column", "grid-row"], gridAxis),
  ...every(["grid-column-start", "grid-column-end", "grid-row-start", "grid-row-end"], gridLine),
  ["grid-area", gridArea],
  ...every(["place-content", "place-items", "place-self"], place),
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
