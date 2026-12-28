import assert from "node:assert/strict";
import { test } from "node:test";
import fontSizes from "../../orion-core/tests/inline_font_sizes.json" with { type: "json" };
import { parseCompound } from "../src/dom/compound.ts";
import { parseCoreValue } from "../src/dom/core-value.ts";
import { cssValue } from "../src/dom/css-value.ts";
import { DEFAULT_FONT_SIZE, inlineStyle } from "../src/dom/inline-style.ts";
import { matchingRules } from "../src/dom/rule-order.ts";
import { escapeIdent, selectorText } from "../src/dom/selector-text.ts";
import { keyframesText } from "../src/dom/keyframes.ts";
import { parseInlineValue, parseStyleTable } from "../src/dom/style-table.ts";

const selector = (compounds: unknown[]): string => selectorText(compounds.map(parseCompound));
const css = (kind: Parameters<typeof cssValue>[0], json: unknown, property = "width") =>
  cssValue(kind, parseCoreValue(json, property), {
    property,
    fontSize: 20,
    fontFamilies: ["Body", "Signs"],
  });

const tint = { isPicture: false, recoloured: () => undefined };
const element = { parentFontSize: DEFAULT_FONT_SIZE, fontFamilies: [], isRoot: false, tint };

test("a family list asks for the bundle's fonts only, and then for the rest of them", () => {
  assert.equal(css("fontFamily", { list: ["Signs"] }), '"orion signs", "orion body"');
  assert.equal(css("fontFamily", { list: ["Arial", "BODY"] }), '"orion body", "orion signs"');
  assert.equal(css("factor", 700, "font-weight"), "700");
});

test("compiled selectors turn back into CSS selectors", () => {
  assert.equal(selector([{ tag: "root" }]), "[data-orion-root]");
  assert.equal(
    selector([
      { classes: ["panel"] },
      { tag: "button", classes: ["primary"], pseudo: ["hover"], combinator: "child" },
      { id: "title", combinator: "descendant" },
    ]),
    ".panel > button.primary:hover #title",
  );
  assert.equal(selector([{}]), "*");
  assert.equal(selector([{ classes: [""] }]), ":not(*)");
});

test("focus states and motion values reach the browser as CSS", () => {
  assert.equal(selector([{ classes: ["item"], pseudo: ["focus-visible"] }]), ".item:focus-visible");
  assert.equal(css("motion", { list: ["border-color", "transform"] }), "border-color, transform");
  assert.equal(css("motion", { list: [{ ms: 150 }, { ms: 0 }] }), "150ms, 0ms");
  assert.equal(css("motion", { bezier: [0, 0, 0.58, 1] }), "cubic-bezier(0, 0, 0.58, 1)");
  assert.equal(css("motion", { translate: [{ px: 0 }, { pct: -50 }] }), "translate(0px, -50%)");
  assert.equal(css("motion", "none"), "none");
});

test("identifiers are escaped like CSS.escape", () => {
  assert.equal(escapeIdent("a:b"), "a\\:b");
  assert.equal(escapeIdent("1st"), "\\31 st");
  assert.equal(escapeIdent("-2"), "-\\32 ");
  assert.equal(escapeIdent("-"), "\\-");
  assert.equal(escapeIdent("ok_-é"), "ok_-é");
});

test("rules order by specificity, then sheet order", () => {
  const { rules } = parseStyleTable({
    version: 0,
    rules: [
      { selector: [{ id: "a" }], declarations: [] },
      { selector: [{ classes: ["x"] }], declarations: [] },
      { selector: [{ tag: "div" }], declarations: [] },
      { selector: [{ classes: ["y"] }], declarations: [] },
    ],
  });
  const order = matchingRules(rules, () => true).map((rule) => rule.selector);
  assert.deepEqual(order, ["div", ".x", ".y", "#a"]);
  assert.deepEqual(
    matchingRules(rules, (s) => s !== ".x").map((rule) => rule.specificity),
    [1, 100, 10_000],
  );
});

test("table values become CSS text the way the core reads them", () => {
  assert.equal(css("dimension", { px: 4 }), "4px");
  assert.equal(css("dimension", { pct: 50 }), "50%");
  assert.equal(css("dimension", { em: 2 }), "2em");
  assert.equal(css("dimension", 0), "0");
  assert.equal(css("dimension", 3), undefined);
  assert.equal(css("lengthPercentageAuto", "auto", "max-width"), "none");
  assert.equal(css("lengthPercentage", "auto", "padding-top"), undefined);
  assert.equal(css("color", { color: [1, 0.5, 0, 0.25] }, "color"), "rgba(255, 128, 0, 0.25)");
  assert.equal(css("length", 6, "border-radius"), "6px");
  assert.equal(css("length", { em: 0.2 }, "letter-spacing"), "0.2em");
  assert.equal(css("factor", { em: 2 }, "flex-grow"), "40");
  assert.equal(css("opacity", 3, "opacity"), "1");
  assert.equal(css("lineHeight", { px: 30 }, "line-height"), "1.5");
  assert.equal(css("lineHeight", { pct: 120 }, "line-height"), undefined);
  assert.equal(css("keyword", "end", "text-align"), "end");
  assert.equal(css("keyword", "sideways", "display"), undefined);
  assert.equal(css("keyword", "auto", "align-self"), "auto");
});

test("inline style starts from the reset and resolves font size like the core", () => {
  const {
    rules: [rule],
  } = parseStyleTable({
    version: 0,
    rules: [
      {
        selector: [{ classes: ["t"] }],
        declarations: [
          ["font-size", { pct: 150 }],
          ["line-height", { px: 36 }],
          ["display", "flex"],
        ],
      },
    ],
  });
  const style = inlineStyle(rule.declarations, element);
  assert.equal(style.fontSize, 24);
  assert.match(style.cssText, /^all: unset; box-sizing: border-box; display: flex;/);
  assert.match(style.cssText, /font-size: 150%; line-height: 1\.5;$/);
  const root = inlineStyle([], { ...element, fontFamilies: ["F"], isRoot: true });
  assert.match(root.cssText, /^all: initial;/);
  assert.match(root.cssText, /font-family: "orion f"; width: 100%; height: 100%;$/);
});

test("own font sizes and layers mean the same as in the core", () => {
  let parentFontSize = DEFAULT_FONT_SIZE;
  for (const { value, size } of fontSizes) {
    const own = parseInlineValue("font-size", value);
    const style = inlineStyle(own ? [own] : [], { ...element, parentFontSize });
    assert.equal(style.fontSize, size);
    parentFontSize = size;
  }
  const { cssText } = inlineStyle([parseInlineValue("z-index", 2)!], element);
  assert.match(cssText, /position: relative;.* z-index: 2;$/);
});

const rule = (extra: object) => ({ version: 0, rules: [{ selector: [{}], ...extra }] });

test("bad tables fail with the core's messages", () => {
  assert.throws(() => parseStyleTable({ version: 1 }), /version Some\(1\) is not supported/);
  assert.throws(() => parseStyleTable({ version: 0 }), /style table: missing rules/);
  assert.throws(
    () => parseStyleTable({ version: 0, rules: [{ selector: [], declarations: [] }] }),
    /style rule: empty selector/,
  );
  assert.throws(() => parseStyleTable(rule({})), /style rule: missing declarations/);
  assert.throws(
    () => parseStyleTable(rule({ declarations: [["float", "left"]] })),
    /unsupported property "float"/,
  );
  assert.throws(
    () => parseStyleTable(rule({ declarations: [["width", true]] })),
    /bad value for width/,
  );
  assert.throws(
    () => parseStyleTable({ version: 0, rules: [{ selector: [{ pseudo: ["visited"] }] }] }),
    /unsupported pseudo-class Some\("visited"\)/,
  );
});

test("pictures and frames reach the browser as CSS", () => {
  const box = [
    [16, 0],
    [0, 50],
    [8, 0],
    [8, 0],
  ];
  assert.equal(
    css("motion", { view_box: box }),
    "xywh(calc(16px + 0%) calc(0px + 50%) calc(8px + 0%) calc(8px + 0%))",
  );
  assert.equal(css("image", { url: 'a "b".png' }), 'url("a \\"b\\".png")');
  assert.equal(css("image", "none"), "none");
  assert.equal(css("parts", { list: [4, { pct: 25 }, 4, 4, "fill"] }), "4 25% 4 4 fill");
  assert.equal(css("parts", { list: [1, { px: 6 }, "auto", 1] }), "1 6px auto 1");
});

test("a tint is a filter on a picture and a recoloured copy on a frame", () => {
  const { rules } = parseStyleTable({
    version: 0,
    rules: [
      {
        selector: [{}],
        declarations: [
          ["border-image-source", { url: "frame.png" }],
          ["-orion-tint", { color: [1, 0.5, 0, 1] }],
        ],
      },
    ],
  });
  const text = (isPicture: boolean) =>
    inlineStyle(rules[0].declarations, {
      ...element,
      tint: { isPicture, recoloured: (url, rgba) => `${rgba.join("-")}/${url}` },
    }).cssText;
  assert.match(text(true), /filter: url\("data:image\/svg\+xml,.*#t"\);/);
  assert.match(text(true), /overflow: clip;/);
  assert.match(text(false), /border-image-source: url\("1-0.5-0-1\/frame.png"\);/);
});

test("tracks, lines and layers reach the browser as CSS", () => {
  const minmax = { call: ["minmax", { px: 60 }, { fr: 1 }] };
  const repeat = { call: ["repeat", "auto-fill", { list: [minmax, "auto"] }] };
  assert.equal(
    css("tracks", { list: [{ pct: 20 }, repeat] }),
    "20% repeat(auto-fill, minmax(60px, 1fr) auto)",
  );
  assert.equal(css("tracks", { list: [] }), "none");
  assert.equal(css("parts", { call: ["span", 2] }), "span 2");
  assert.equal(css("parts", -1), "-1");
  assert.equal(css("parts", "auto"), "auto");
  assert.equal(css("keyword", "column dense", "grid-auto-flow"), "column dense");
  assert.equal(css("keyword", "auto", "justify-self"), "auto");
});

const color = (property: string, red: number) => ({
  property,
  kind: "color" as const,
  value: parseCoreValue({ color: [red, 0, 0, 1] }, property),
});

test("the last colour of a side wins, alone or with the others", () => {
  const sides = [color("border-top-color", 1), color("border-color", 0)];
  const { cssText } = inlineStyle([...sides, color("border-left-color", 1)], element);
  assert.match(cssText, /border-top-color: rgba\(0, 0, 0, 1\)/);
  assert.match(cssText, /border-left-color: rgba\(255, 0, 0, 1\)/);
});

test("transforms and animations reach the browser as CSS", () => {
  const list = [{ translate: [{ px: 0 }, { pct: 10 }] }, { call: ["scale", 2, 1] }];
  assert.equal(css("parts", { list }), "translate(0px, 10%) scale(2, 1)");
  assert.equal(css("parts", { list: [{ call: ["rotate", -45] }] }), "rotate(-45deg)");
  const { keyframes, rules } = parseStyleTable({
    version: 0,
    rules: [{ selector: [{}], declarations: [["animation-name", { list: ["glow", "none"] }]] }],
    keyframes: [
      {
        name: "glow",
        frames: [
          { offset: 0.25, easing: { bezier: [0, 0, 1, 1] }, declarations: [["opacity", 0.5]] },
          { offset: 1, declarations: [["-orion-tint", { color: [1, 0, 0, 1] }]] },
        ],
      },
    ],
  });
  const [onBox, onPicture] = keyframesText(keyframes).split("\n");
  assert.equal(
    onBox,
    "@keyframes glow { 25% { opacity: 0.5; animation-timing-function: cubic-bezier(0, 0, 1, 1); } 100% {  } }",
  );
  assert.match(onPicture ?? "", /^@keyframes glow-on-picture .*100% \{ filter: url/);
  const names = (isPicture: boolean) =>
    /animation-name: ([^;]+);/.exec(
      inlineStyle(rules[0]?.declarations ?? [], { ...element, tint: { ...tint, isPicture } })
        .cssText,
    )?.[1];
  assert.equal(names(false), "glow, none");
  assert.equal(names(true), "glow-on-picture, none");
  assert.throws(
    () => parseStyleTable({ version: 0, rules: [], keyframes: [{ name: "a" }] }),
    /missing frames/,
  );
});
