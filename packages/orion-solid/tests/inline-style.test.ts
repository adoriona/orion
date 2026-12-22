import { type StyleInput, takeOps } from "@adoriona/orion-dom";
import assert from "node:assert/strict";
import { test } from "node:test";
import { createSignal } from "solid-js";
import { createElement, effect, render, setProp } from "../src/index.ts";

const sent = () =>
  (JSON.parse(takeOps() ?? "[]") as unknown[][])
    .filter(([name]) => name === "y")
    .map((op) => op.slice(2));

test("the style prop sends only what changed", () => {
  const [style, setStyle] = createSignal<Record<string, StyleInput>>({ width: "40%", opacity: 1 });
  const leave = render(() => {
    const element = createElement("div");
    effect((previous?: object) => setProp(element, "style", style(), previous));
    return element as unknown as Element;
  });
  assert.deepEqual(sent(), [
    ["width", { pct: 40 }],
    ["opacity", 1],
  ]);
  setStyle({ width: "41%", "max-width": 9 });
  assert.deepEqual(sent(), [
    ["opacity", null],
    ["width", { pct: 41 }],
    ["max-width", { px: 9 }],
  ]);
  leave();
});
