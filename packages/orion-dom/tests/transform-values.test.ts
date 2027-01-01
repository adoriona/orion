import assert from "node:assert/strict";
import { test } from "node:test";
import { transform } from "../src/transform-values.ts";

/** The same text with a space that only the long way takes. */
const spaced = (text: string) => text.replaceAll("(", "( ");

test("what moving code writes reads the same by the short way and by the long one", () => {
  for (const text of [
    "translate(12px)",
    "translate(-0.5px, 3.25px)",
    "translate(1px, 2px) rotate(-8deg) scale(1.2)",
    "translate(1px, 2px)  rotate(0deg)scale(1.5, -0.25) rotate(360deg) ",
    "rotate(45.125deg)",
    "scale(0)",
    "scale(1, 0.001)",
  ]) {
    assert.ok(transform(text), text);
    assert.deepEqual(transform(text), transform(spaced(text)), text);
  }
});

test("the short way leaves every other text to the long one", () => {
  assert.deepEqual(transform("translate(3px, 0)"), { translate: [{ px: 3 }, { px: 0 }] });
  assert.deepEqual(transform("translate(0, 50%)"), { translate: [{ px: 0 }, { pct: 50 }] });
  assert.deepEqual(transform("translate(1px,2px)"), { translate: [{ px: 1 }, { px: 2 }] });
  assert.deepEqual(transform("translate(1px) scale(50%)"), {
    list: [{ translate: [{ px: 1 }, { px: 0 }] }, { call: ["scale", 0.5, 0.5] }],
  });
  assert.deepEqual(transform("rotate(0)"), { list: [{ call: ["rotate", 0] }] });
});

test("the short way takes nothing that is not a transform", () => {
  for (const text of [
    "",
    "translate(3)",
    "translate(3px, 2)",
    "translate(3px, 2px, 1px)",
    "translate(3deg)",
    "scale(2px)",
    "scale(1, 2px)",
    "rotate(3)",
    "rotate(3deg, 2)",
    "translate(1px) and more",
    "translate(1px), scale(2)",
    "translate(.px)",
  ])
    assert.equal(transform(text), undefined, text);
});
