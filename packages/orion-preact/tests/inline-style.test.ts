import { takeOps } from "@adoriona/orion-dom";
import assert from "node:assert/strict";
import { test } from "node:test";
import { type CSSProperties, h } from "preact";
import { render } from "../src/index.ts";

const sent = () =>
  (JSON.parse(takeOps() ?? "[]") as unknown[][])
    .filter(([name]) => name === "y")
    .map((op) => op.slice(2));

const show = (style?: string | CSSProperties) => {
  render(h("div", { style }));
  return sent();
};

test("the style prop sends only what changed", (context) => {
  const warn = context.mock.method(console, "warn", () => {});
  assert.deepEqual(show({ width: "40%", minHeight: 8, opacity: 1 }), [
    ["width", { pct: 40 }],
    ["min-height", { px: 8 }],
    ["opacity", 1],
  ]);
  assert.deepEqual(show({ width: "41%", opacity: 1 }), [
    ["min-height", null],
    ["width", { pct: 41 }],
  ]);
  assert.deepEqual(show("opacity: 1; left: 3px"), [
    ["width", null],
    ["left", { px: 3 }],
  ]);
  assert.deepEqual(show({ color: "red" }), [
    ["opacity", null],
    ["left", null],
  ]);
  assert.match(String(warn.mock.calls[0].arguments[0]), /color is not supported/);
  render(null);
});
