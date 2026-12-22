import assert from "node:assert/strict";
import { test } from "node:test";
import { compileCss } from "../src/css/compile-css.ts";
import { expandDeclaration } from "../src/css/expand-declaration.ts";
import { parseLength } from "../src/css/parse-length.ts";
import { parseColor } from "../src/css/parse-color.ts";
import { parseSelector } from "../src/css/parse-selector.ts";

test("compiles selectors and expands shorthands", () => {
  const { table, errors } = compileCss(`
    :root { display: flex; }
    .panel > button.primary:hover, #title { padding: 4px 8px; border: 2px solid #fff; gap: 10px; }
  `);
  assert.deepEqual(errors, []);
  assert.equal(table.version, 0);
  assert.deepEqual(table.rules[0].selector, [{ tag: "root" }]);
  assert.deepEqual(table.rules[1].selector, [
    { classes: ["panel"] },
    { tag: "button", classes: ["primary"], pseudo: ["hover"], combinator: "child" },
  ]);
  assert.deepEqual(table.rules[2].selector, [{ id: "title" }]);
  const decls = Object.fromEntries(table.rules[1].declarations);
  assert.deepEqual(decls["padding-top"], { px: 4 });
  assert.deepEqual(decls["padding-left"], { px: 8 });
  assert.deepEqual(decls["border-left-width"], { px: 2 });
  assert.deepEqual(decls["border-color"], { color: [1, 1, 1, 1] });
  assert.deepEqual(decls["column-gap"], { px: 10 });
});

test("float is an error with its line and the alternative", () => {
  const { errors } = compileCss(".a {\n  color: red;\n  float: left;\n}");
  assert.equal(errors.length, 1);
  assert.equal(errors[0].line, 3);
  assert.match(errors[0].message, /float is not supported; use display: flex/);
});

test("nothing outside the contract passes silently", () => {
  const { errors } = compileCss(`
    .a + .b { color: red; }
    .c::before { color: red; }
    .d { display: inline-block; box-shadow: none; width: 2cm; color: hsl(0 0% 0%); }
    @media (orientation: portrait) { .e { color: red; } }
  `);
  assert.equal(errors.length, 7);
});

test("colors", () => {
  assert.deepEqual(parseColor("#f00"), { color: [1, 0, 0, 1] });
  assert.deepEqual(parseColor("#00000080"), { color: [0, 0, 0, 128 / 255] });
  assert.deepEqual(parseColor("rgba(255, 0, 0, 0.5)"), { color: [1, 0, 0, 0.5] });
  assert.deepEqual(parseColor("transparent"), { color: [0, 0, 0, 0] });
});

test("selectors reject what the core cannot match", () => {
  assert.throws(() => parseSelector("a ~ b"));
  assert.throws(() => parseSelector("[data-x]"));
  assert.throws(() => parseSelector(".a:checked"));
  assert.throws(() => parseSelector(".a:focus-visible", 1));
  assert.deepEqual(parseSelector("button:focus-visible"), [
    { tag: "button", pseudo: ["focus-visible"] },
  ]);
  assert.deepEqual(parseSelector("div .a"), [{ tag: "div" }, { classes: ["a"] }]);
});

test("shorthands expand through the property table", () => {
  assert.deepEqual(expandDeclaration("flex", "none"), [
    ["flex-grow", 0],
    ["flex-shrink", 0],
    ["flex-basis", "auto"],
  ]);
  assert.deepEqual(expandDeclaration("flex", "2"), [
    ["flex-grow", 2],
    ["flex-shrink", 1],
    ["flex-basis", { pct: 0 }],
  ]);
  assert.deepEqual(expandDeclaration("inset", "0 auto"), [
    ["top", { px: 0 }],
    ["right", "auto"],
    ["bottom", { px: 0 }],
    ["left", "auto"],
  ]);
  assert.deepEqual(expandDeclaration("position", "static"), [["position", "relative"]]);
  assert.deepEqual(expandDeclaration("line-height", "1.5"), [["line-height", 1.5]]);
  assert.deepEqual(expandDeclaration("border-style", "solid"), []);
  assert.throws(() => expandDeclaration("border-top", "1px solid red"), /per-side border/);
  assert.throws(() => expandDeclaration("width", "1px 2px"), /width takes one value/);
  assert.deepEqual(expandDeclaration("overflow", "hidden auto"), [
    ["overflow-x", "hidden"],
    ["overflow-y", "auto"],
  ]);
  assert.throws(() => expandDeclaration("overflow", "overlay"), /"overlay" is not supported/);
  assert.deepEqual(expandDeclaration("direction", "rtl"), [["direction", "rtl"]]);
});

test("lengths by unit", () => {
  assert.deepEqual(parseLength("2rem"), { px: 32 });
  assert.deepEqual(parseLength("1.5em"), { em: 1.5 });
  assert.throws(() => parseLength("50%", { percent: false }), /percentages are not valid here/);
  assert.throws(() => parseLength("10vw"), /vw is part of the CSS contract/);
  assert.throws(() => parseLength("1cm"), /physical unit cm is not supported; use px/);
  assert.throws(() => parseLength("auto"), /auto is not valid here/);
});

test("names inherited from Object are not properties or colors", () => {
  const { errors } = compileCss(".x { constructor: red; color: constructor; }");
  assert.match(errors[0].message, /unknown or unsupported property "constructor"/);
  assert.match(errors[1].message, /"constructor" is not a supported color/);
});

test("a pinned contract rejects properties added after it", () => {
  const css = ".a { overflow-y: auto; direction: rtl; color: red; }";
  assert.deepEqual(compileCss(css).errors, []);
  const { errors } = compileCss(css, { contract: 0 });
  assert.deepEqual(
    errors.map((e) => e.message),
    [
      "overflow-y needs CSS contract 1; this UI pins contract 0",
      "direction needs CSS contract 1; this UI pins contract 0",
    ],
  );
});

test("transitions expand into list longhands", () => {
  const { table, errors } = compileCss(
    ".a { transition: opacity 200ms ease-out, transform 0.3s cubic-bezier(0.2, 0, 0, 1) 50ms; }",
  );
  assert.deepEqual(errors, []);
  const decls = Object.fromEntries(table.rules[0].declarations);
  assert.deepEqual(decls["transition-property"], { list: ["opacity", "transform"] });
  assert.deepEqual(decls["transition-duration"], { list: [{ ms: 200 }, { ms: 300 }] });
  assert.deepEqual(decls["transition-timing-function"], {
    list: [{ bezier: [0, 0, 0.58, 1] }, { bezier: [0.2, 0, 0, 1] }],
  });
  assert.deepEqual(decls["transition-delay"], { list: [{ ms: 0 }, { ms: 50 }] });
});

test("transform takes one translate function", () => {
  assert.deepEqual(expandDeclaration("transform", "translateY(-4px)"), [
    ["transform", { translate: [{ px: 0 }, { px: -4 }] }],
  ]);
  assert.deepEqual(expandDeclaration("transform", "translate(50%, 1em)"), [
    ["transform", { translate: [{ pct: 50 }, { em: 1 }] }],
  ]);
  assert.throws(() => expandDeclaration("transform", "scale(2)"), /not implemented yet/);
  assert.throws(
    () => expandDeclaration("transform", "translateX(1px) translateY(2px)"),
    /one translate/,
  );
});

test("transitions reject what the core cannot animate", () => {
  assert.throws(() => expandDeclaration("transition", "width 1s"), /not supported/);
  assert.throws(() => expandDeclaration("transition-duration", "-1s"), /negative/);
  assert.throws(() => expandDeclaration("transition-timing-function", "steps(4)"), /not an easing/);
  assert.throws(() => expandDeclaration("transition", "opacity 1s", 1), /needs CSS contract 2/);
});

const FONTS = [
  { family: "Body", weight: 400 },
  { family: "Body", weight: 700 },
  { family: "Big Signs", weight: 900 },
];
const fontLint = (body: string) => compileCss(`.a { ${body} }`, { fonts: FONTS });
const fontMessages = (body: string) => fontLint(body).errors.map((error) => error.message);

test("fonts are named and weighed as the bundle declares them", () => {
  const { table, errors } = fontLint(`font-family: "Big Signs", body; font-weight: 900;`);
  assert.deepEqual(errors, []);
  assert.deepEqual(table.rules[0].declarations, [
    ["font-family", { list: ["Big Signs", "body"] }],
    ["font-weight", 900],
  ]);
  assert.deepEqual(fontLint("font-weight: bold").table.rules[0].declarations, [
    ["font-weight", 700],
  ]);
});

test("a family or a weight without a file is an error", () => {
  assert.deepEqual(fontMessages("font-weight: 600"), [
    "font-weight: 600 has no font file; the bundle has 400, 700, 900",
  ]);
  assert.deepEqual(fontMessages("font-weight: bold; font-family: Big Signs"), [
    'font-weight: 700 has no font file; "Big Signs" has 900',
  ]);
  assert.deepEqual(fontMessages("font-family: Body, sans-serif"), [
    'font-family: "sans-serif" is not a font of this bundle (Body, Big Signs)',
  ]);
  assert.match(fontMessages("font-weight: bolder")[0], /bolder and lighter are not supported/);
  assert.match(fontMessages("font-weight: 0")[0], /out of range/);
  assert.match(fontMessages("font-family: Body,")[0], /cannot read/);
  assert.deepEqual(compileCss(".a { font-weight: 600 }").errors, []);
});
