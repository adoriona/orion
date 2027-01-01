import assert from "node:assert/strict";
import { test, type TestContext } from "node:test";
import fontSizes from "../../orion-core/tests/inline_font_sizes.json" with { type: "json" };
import { document, type StyleInput, takeOps } from "../src/index.ts";

const ops = (): unknown[][] => JSON.parse(takeOps() ?? "[]");
const box = () => {
  const element = document.createElement("div");
  ops();
  return element;
};
const quiet = (context: TestContext) => context.mock.method(console, "warn", () => {});

test("each value reaches the core typed, and only when it changes", () => {
  const element = box();
  const sent = (name: string, value: StyleInput) => {
    element.style.setProperty(name, value);
    return ops().map((op) => op[3]);
  };
  assert.deepEqual(sent("left", 12), [{ px: 12 }]);
  assert.deepEqual(sent("left", 12), []);
  assert.deepEqual(sent("top", "-0.5em"), [{ em: -0.5 }]);
  assert.deepEqual(sent("width", "62.5%"), [{ pct: 62.5 }]);
  assert.deepEqual(sent("minWidth", "2rem"), [{ px: 32 }]);
  assert.deepEqual(sent("min-width", "auto"), ["auto"]);
  assert.deepEqual(sent("opacity", "0.5"), [0.5]);
  assert.deepEqual(sent("transform", "translate(1e-7px, 50%)"), [
    { translate: [{ px: 1e-7 }, { pct: 50 }] },
  ]);
  assert.deepEqual(sent("transform", "translateY(4px)"), [{ translate: [{ px: 0 }, { px: 4 }] }]);
  assert.deepEqual(sent("transform", "none"), [{ translate: [{ px: 0 }, { px: 0 }] }]);
  assert.deepEqual(sent("objectViewBox", "xywh(8px 0 16px 50%)"), [
    {
      view_box: [
        [8, 0],
        [0, 0],
        [16, 0],
        [0, 50],
      ],
    },
  ]);
  assert.deepEqual(sent("objectViewBox", "inset(1px 2px)"), [
    {
      view_box: [
        [2, 0],
        [1, 0],
        [-4, 100],
        [-2, 100],
      ],
    },
  ]);
  assert.deepEqual(sent("objectViewBox", "none"), ["none"]);
  assert.deepEqual(sent("transform", "translate(0, 1em) scale(1.5, 50%) rotate(-0.25turn)"), [
    {
      list: [
        { translate: [{ px: 0 }, { em: 1 }] },
        { call: ["scale", 1.5, 0.5] },
        { call: ["rotate", -90] },
      ],
    },
  ]);
  assert.deepEqual(sent("transformOrigin", "bottom left"), [{ list: [{ pct: 0 }, { pct: 100 }] }]);
  assert.deepEqual(sent("transform", null), [null]);
  assert.deepEqual(sent("transform", ""), []);
  assert.deepEqual(sent("fontSize", 12), [{ px: 12 }]);
  assert.deepEqual(sent("zIndex", 3), [3]);
  assert.deepEqual(sent("z-index", "-2"), [-2]);
  assert.deepEqual(sent("zIndex", "auto"), ["auto"]);
});

test("font sizes keep the unit the core inherits them with", () => {
  for (const { text, value } of fontSizes) {
    const { id, style } = box();
    style.fontSize = text;
    assert.deepEqual(ops(), value === null ? [] : [["y", id, "font-size", value]]);
  }
});

test("fields, text and properties are the same style", () => {
  const { id, style } = box();
  style.maxHeight = "10px";
  style.opacity = 0;
  assert.equal(style.cssText, "max-height: 10px; opacity: 0;");
  ops();
  style.cssText = "opacity: 0; left: 3px";
  assert.deepEqual(ops(), [
    ["y", id, "max-height", null],
    ["y", id, "left", { px: 3 }],
  ]);
  assert.equal(style.getPropertyValue("left"), "3px");
});

test("a new style prop leaves alone what code has set", () => {
  const { id, style } = box();
  style.update({ width: "10%" }, null);
  style.transform = "translateX(5px)";
  ops();
  style.update({ width: "20%" }, { width: "10%" });
  assert.deepEqual(ops(), [["y", id, "width", { pct: 20 }]]);
  style.update(undefined, { width: "20%" });
  assert.equal(style.cssText, "transform: translateX(5px);");
});

test("names and values outside the list warn once and change nothing", (context) => {
  const warn = quiet(context);
  const { style } = box();
  const loose = style as unknown as Record<string, string>;
  loose.color = "red";
  loose.color = "blue";
  style.setProperty("width", "wide");
  style.setProperty("width", -1);
  style.setProperty("left", Number.NaN);
  style.setProperty("font-size", "auto");
  style.setProperty("z-index", 1.5);
  style.setProperty("transform", "skew(2deg)");
  style.setProperty("transform-origin", "left right");
  assert.deepEqual(ops(), []);
  assert.deepEqual(
    warn.mock.calls.map((call) => call.arguments[0]),
    [
      "[orion] inline style: color is not supported; use a class from a CSS file",
      '[orion] inline style: "wide" is not a value for width',
      '[orion] inline style: "NaN" is not a value for left',
      '[orion] inline style: "auto" is not a value for font-size',
      '[orion] inline style: "1.5" is not a value for z-index',
      '[orion] inline style: "skew(2deg)" is not a value for transform',
      '[orion] inline style: "left right" is not a value for transform-origin',
    ],
  );
});

test("a transform in numbers is the same as its text", (context) => {
  const { id, style } = box();
  style.setTransform(["translate", 12.5, -3], ["rotate", -8], ["scale", 1.2, 1]);
  const sent = ops();
  const text = "translate(12.5px, -3px) rotate(-8deg) scale(1.2, 1)";
  assert.equal(style.transform, text);
  assert.equal(style.cssText, `transform: ${text};`);
  const other = box();
  other.style.transform = text;
  assert.deepEqual(sent, [["y", id, "transform", ops()[0]?.[3]]]);
  style.setTransform(["translate", 1, 2]);
  assert.deepEqual(ops(), [["y", id, "transform", { translate: [{ px: 1 }, { px: 2 }] }]]);
  quiet(context);
  style.setTransform(["rotate", Number.NaN]);
  style.setTransform();
  assert.deepEqual(ops(), []);
  assert.equal(style.transform, "translate(1px, 2px)");
  style.transform = null;
  assert.deepEqual(ops(), [["y", id, "transform", null]]);
  assert.equal(style.transform, "");
});

test("a removed element takes no more styles", () => {
  const element = document.root.appendChild(box());
  element.remove();
  ops();
  element.style.left = 4;
  assert.deepEqual(ops(), []);
});
