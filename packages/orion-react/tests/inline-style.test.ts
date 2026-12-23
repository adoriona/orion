import { takeOps } from "@adoriona/orion-dom";
import assert from "node:assert/strict";
import { test } from "node:test";
import { setImmediate } from "node:timers/promises";
import { type CSSProperties, createElement } from "react";
import { createRoot } from "../src/index.ts";

// Turns of the event loop, not milliseconds: on a busy machine a timer can beat the render.
const TURNS = 20;
const settle = async () => {
  for (let turn = 0; turn < TURNS; turn++) await setImmediate();
};
const sent = () =>
  (JSON.parse(takeOps() ?? "[]") as unknown[][])
    .filter(([name]) => name === "y")
    .map((op) => op.slice(2));

test("the style prop sends only what changed", async () => {
  const root = createRoot();
  const show = async (style?: CSSProperties) => {
    root.render(createElement("div", { style }));
    await settle();
    return sent();
  };
  assert.deepEqual(await show({ width: "40%", opacity: 1 }), [
    ["width", { pct: 40 }],
    ["opacity", 1],
  ]);
  assert.deepEqual(await show({ width: "41%", opacity: 1 }), [["width", { pct: 41 }]]);
  assert.deepEqual(await show({ left: 3, opacity: 1 }), [
    ["width", null],
    ["left", { px: 3 }],
  ]);
  assert.deepEqual(await show(), [
    ["left", null],
    ["opacity", null],
  ]);
  root.unmount();
});
