const LATER = "is part of the CSS contract but not implemented yet";

export const later = (subject: string): string => `${subject} ${LATER}`;
export const newerContract = (prop: string, since: number, pinned: number): string =>
  `${prop} needs CSS contract ${since}; this UI pins contract ${pinned}`;

export const UNSUPPORTED_PROPERTIES = new Map<string, string>([
  ["float", "float is not supported; use display: flex"],
  ["clear", "clear is not supported; use display: flex"],
  ["columns", "multi-column layout is not supported; use display: grid or flex"],
  ["column-count", "multi-column layout is not supported; use display: grid or flex"],
  ["filter", "filter is not supported (optional in O4)"],
  ["backdrop-filter", "backdrop-filter is not supported (optional in O4)"],
]);

export const AUTO_NOT_VALID = "auto is not valid here";
export const notALength = (token: string): string => `"${token}" is not a length`;
export const PERCENT_NOT_VALID = "percentages are not valid here";
export const physicalUnit = (unit: string): string =>
  `physical unit ${unit} is not supported; use px`;

export const badColor = (token: string): string => `bad color "${token}"`;
export const unsupportedColor = (token: string): string =>
  `"${token}" is not a supported color (use #hex, rgb(), rgba() or a basic name)`;
export const notANumber = (token: string): string => `"${token}" is not a number`;

export const IMPORTANT_UNSUPPORTED = "!important is not supported";
export const VAR_CALC_LATER = later("var() and calc()");
export const takesOneValue = (prop: string): string => `${prop} takes one value`;
export const takesOneToFour = (prop: string): string => `${prop} takes 1 to 4 values`;
export const GAP_ARITY = "gap takes 1 or 2 values";
export const OVERFLOW_ARITY = "overflow takes 1 or 2 values";
export const PER_CORNER_RADIUS_LATER = later("per-corner border-radius");
export const unsupportedKeyword = (prop: string, keyword: string): string =>
  `${prop}: "${keyword}" is not supported`;
export const unsupportedDisplay = (keyword: string): string =>
  `display: ${keyword} is not supported; use flex, grid or block`;
export const unsupportedPosition = (keyword: string): string =>
  `position: ${keyword} is not supported yet; use relative or absolute`;
export const unsupportedBorderStyleProperty = (keyword: string): string =>
  `border-style: ${keyword} is not supported; only solid`;
export const unsupportedBorderStyle = (keyword: string): string =>
  `border style ${keyword} is not supported; only solid`;
export const BACKGROUND_LAYERS_LATER = `${later("background with images or layers")}; use background-color`;
export const unknownProperty = (prop: string): string =>
  `unknown or unsupported property "${prop}"`;

export const takesOneOrTwo = (prop: string): string => `${prop} takes 1 or 2 values`;
export const badZIndex = (token: string): string =>
  `z-index: "${token}" is not a whole number or auto`;

export const NAMED_LINES_LATER = `${later("named grid lines")}; use line numbers`;
export const TRACK_LIST_EMPTY = (prop: string): string => `${prop} needs at least one track`;
export const unknownTrack = (token: string): string =>
  `"${token}" is not a track size here (use px, %, fr, auto, min-content, max-content, minmax(), fit-content() or repeat())`;
export const trackArity = (token: string, count: number): string =>
  `${token} takes ${count} value${count === 1 ? "" : "s"}`;
export const badRepeatCount = (token: string): string =>
  `repeat(): "${token}" is not a count (use a whole number, auto-fill or auto-fit)`;
export const ONE_AUTO_REPEAT = "only one repeat() can use auto-fill or auto-fit";
export const AUTO_REPEAT_FIXED =
  "auto-fill and auto-fit need tracks with a fixed size, such as 80px or minmax(80px, 1fr)";
export const badGridFlow = (text: string): string =>
  `grid-auto-flow: "${text}" is not supported; use row or column, with or without dense`;
export const badGridLine = (text: string): string =>
  `"${text}" is not a grid line (use a number, span and a number, or auto)`;
export const gridLineArity = (prop: string): string => `${prop} takes a start and an end line`;
export const gridAreaArity = "grid-area takes up to 4 lines";

export const NEGATIVE_LENGTH = (token: string): string => `"${token}" cannot be negative here`;
export const badImage = (token: string): string =>
  `"${token}" is not a picture; use url("file.png")`;
export const emptyUrl = (token: string): string => `"${token}" names no file`;
export const badSlice = (token: string): string =>
  `border-image-slice: "${token}" is not a number of picture pixels or a percentage`;
export const BORDER_IMAGE_PARTS =
  "border-image takes one picture, then slice / width (for example url(frame.png) 12 fill / 12px)";
export const BORDER_IMAGE_OUTSET_LATER = later("border-image-outset");
export const borderImageRepeatLater = (keyword: string): string =>
  `${later(`border-image-repeat: ${keyword}`)}; use stretch`;
export const viewBoxShape = (text: string): string =>
  `object-view-box: cannot read "${text}"; use xywh(x y width height) or inset() with px or %`;
export const viewBoxArity = (text: string): string =>
  `${text} has the wrong number of values (xywh takes 4, inset 1 to 4)`;

export const RELATIVE_WEIGHT =
  "font-weight: bolder and lighter are not supported; use normal, bold or a number";
export const fontWeightRange = (token: string): string =>
  `font-weight: ${token} is out of range (1 to 1000)`;
export const badFamilyList = (value: string): string =>
  `font-family: cannot read "${value}" (names separated by commas; quote a name with symbols)`;
export const unknownFamily = (name: string, known: string[]): string =>
  `font-family: "${name}" is not a font of this bundle (${known.join(", ") || "it has none"})`;
export const weightWithoutFile = (weight: string, known: number[], family?: string): string =>
  `font-weight: ${weight} has no font file; ${family ? `"${family}"` : "the bundle"} has ${known.join(", ") || "none"}`;

export const notATime = (token: string): string => `"${token}" is not a time (use ms or s)`;
export const NEGATIVE_DURATION = "a duration cannot be negative";
export const unsupportedTransition = (prop: string): string =>
  `transitions on "${prop}" are not supported; use opacity, color, background-color, border-color, transform or -orion-tint`;
export const unknownEasing = (token: string): string =>
  `"${token}" is not an easing (use ease, linear, ease-in, ease-out, ease-in-out or cubic-bezier())`;
export const bezierArity = (token: string): string => `${token} needs 4 numbers`;
export const transitionItemArity = (item: string): string =>
  `"${item}" has more than two times (duration and delay)`;
export const unknownTransform = (token: string): string =>
  `"${token}" is not a supported transform; use translate(), scale() or rotate()`;
export const flatTransform = (name: string): string =>
  `${name}() is not supported; use translate(), scale() and rotate()`;
export const transformArity = (token: string, most: number): string =>
  `${token} takes ${most === 1 ? "one value" : `1 to ${most} values`}`;
export const notAnAngle = (token: string): string =>
  `"${token}" is not an angle (use deg, turn, rad or grad)`;
export const ORIGIN_ARITY = "transform-origin takes 1 or 2 values";
export const originAxes = (value: string): string =>
  `transform-origin: "${value}" does not name one place on each axis`;

export const badAnimationName = (token: string): string => `"${token}" is not an animation name`;
export const badIterations = (token: string): string =>
  `animation: cannot read "${token}" (a count is a number or infinite)`;
export const animationItemArity = (item: string): string =>
  `animation: "${item}" says the same thing twice`;
export const unknownAnimation = (name: string): string =>
  `animation: this file has no @keyframes ${name}`;
export const badKeyframesName = (name: string): string =>
  `@keyframes: "${name}" is not a name for an animation`;
export const badKeyframe = (selector: string): string =>
  `"${selector}" is not a keyframe (use from, to or a percentage up to 100%)`;
export const notAnimated = (prop: string): string =>
  `keyframes cannot animate "${prop}"; use opacity, color, background-color, border-color, transform or -orion-tint`;

export const EMPTY_SELECTOR = "empty selector";
export const SIBLING_COMBINATORS = "sibling combinators (+, ~) are not supported";
export const PSEUDO_ELEMENTS = "pseudo-elements are not supported (planned for O4)";
export const ATTRIBUTE_SELECTORS_LATER = later("attribute selectors");
export const HAS_UNSUPPORTED = ":has() is not supported";
export const SELECTOR_STARTS_WITH_CHILD = "selector cannot start with >";
export const SELECTOR_ENDS_WITH_CHILD = "selector cannot end with >";
export const pseudoClassLater = (name: string): string => later(`:${name}`);
export const unsupportedPseudoClass = (name: string): string => `:${name} is not supported`;
export const unparsableSelector = (part: string): string => `cannot parse selector "${part}"`;

export const atRuleLater = (name: string): string => later(`at-rule ${name}`);
export const EXPECTED_OPEN_BRACE = "expected {";
export const MISSING_CLOSE_BRACE = "missing }";
export const NESTED_RULES = "nested rules are not supported";
export const expectedDeclaration = (chunk: string): string =>
  `expected "property: value" in "${chunk}"`;
