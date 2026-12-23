type KeywordMap = ReadonlyMap<string, string>;

const ALIGN_CONTENT = [
  "normal",
  "flex-start",
  "start",
  "flex-end",
  "end",
  "center",
  "stretch",
  "space-between",
  "space-around",
  "space-evenly",
];

const ALIGN_ITEMS = [
  "normal",
  "flex-start",
  "start",
  "flex-end",
  "end",
  "center",
  "baseline",
  "stretch",
];

const same = (names: string[]): KeywordMap => new Map(names.map((name) => [name, name]));

const OVERFLOW: KeywordMap = new Map([
  ["visible", "visible"],
  ["clip", "clip"],
  ["hidden", "hidden"],
  ["scroll", "auto"],
  ["auto", "auto"],
]);

export const KEYWORDS: ReadonlyMap<string, KeywordMap> = new Map([
  ["display", same(["block", "flex", "grid", "none"])],
  ["position", same(["relative", "absolute"])],
  ["flex-direction", same(["row", "column", "row-reverse", "column-reverse"])],
  ["flex-wrap", same(["nowrap", "wrap", "wrap-reverse"])],
  ["justify-content", same(ALIGN_CONTENT)],
  ["align-content", same(ALIGN_CONTENT)],
  ["align-items", same(ALIGN_ITEMS)],
  ["align-self", same(ALIGN_ITEMS)],
  ["justify-items", same(ALIGN_ITEMS)],
  ["justify-self", same(ALIGN_ITEMS)],
  ["grid-auto-flow", same(["row", "column", "row dense", "column dense"])],
  ["white-space", same(["normal", "nowrap", "pre", "pre-wrap", "pre-line"])],
  ["pointer-events", same(["auto", "none"])],
  ["image-rendering", same(["auto", "pixelated"])],
  ["text-overflow", same(["clip", "ellipsis"])],
  [
    "text-align",
    new Map([
      ["left", "left"],
      ["start", "start"],
      ["center", "center"],
      ["right", "right"],
      ["end", "end"],
    ]),
  ],
  ["direction", same(["ltr", "rtl"])],
  ["overflow-x", OVERFLOW],
  ["overflow-y", OVERFLOW],
]);

// The core resets these on any unknown keyword instead of keeping the previous value.
export const UNKNOWN_KEYWORD: KeywordMap = new Map([
  ["align-self", "auto"],
  ["justify-self", "auto"],
]);

export const AUTO_LENGTH: KeywordMap = new Map([
  ["max-width", "none"],
  ["max-height", "none"],
]);
