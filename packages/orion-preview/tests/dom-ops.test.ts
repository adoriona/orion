import assert from "node:assert/strict";
import { test } from "node:test";
import { applyOps, type OpTarget } from "../src/dom/op-handlers.ts";

function recorder(): { target: OpTarget; calls: unknown[][] } {
  const calls: unknown[][] = [];
  const record =
    (name: string) =>
    (...args: unknown[]) =>
      calls.push([name, ...args]);
  const target: OpTarget = {
    tree: {
      createElement: record("createElement"),
      createText: record("createText"),
      insert: record("insert"),
      remove: record("remove"),
      setAttribute: record("setAttribute"),
      setText: record("setText"),
      setStyle: record("setStyle"),
    },
    setStyleSheet: (key, sheet) => calls.push(["setStyleSheet", key, sheet.rules.length]),
  };
  return { target, calls };
}

test("ops route to the tree with the core's argument shapes", () => {
  const { target, calls } = recorder();
  const table = { version: 0, rules: [{ selector: [{ tag: "div" }], declarations: [] }] };
  applyOps(
    target,
    JSON.stringify([
      ["S", "app.css", table],
      ["c", 1, "div"],
      ["t", 2, "hi"],
      ["i", 0, 1, null],
      ["i", 1, 2],
      ["a", 1, "class", "box"],
      ["x", 1, "class"],
      ["y", 1, "width", { pct: 50 }],
      ["y", 1, "width", null],
      ["s", 2, "ho"],
      ["r", 0, 1],
    ]),
  );
  assert.deepEqual(calls, [
    ["setStyleSheet", "app.css", 1],
    ["createElement", 1, "div"],
    ["createText", 2, "hi"],
    ["insert", 0, 1, null],
    ["insert", 1, 2, null],
    ["setAttribute", 1, "class", "box"],
    ["setAttribute", 1, "class", null],
    [
      "setStyle",
      1,
      "width",
      { property: "width", kind: "dimension", value: { kind: "pct", amount: 50 } },
    ],
    ["setStyle", 1, "width", null],
    ["setText", 2, "ho"],
    ["remove", 0, 1],
  ]);
});

test("bad ops fail with the core's messages", () => {
  const { target } = recorder();
  const fails = (batch: string, message: RegExp) =>
    assert.throws(() => applyOps(target, batch), message);
  fails("{", /^Error: ops: /);
  fails("[1]", /each op must be an array/);
  fails('[["z"]]', /unknown op "z"/);
  fails("[[3]]", /op None: argument 0 must be a string/);
  fails('[["c", -1, "div"]]', /op Some\("c"\): argument 1 must be a node id/);
  fails('[["t", 1]]', /op Some\("t"\): argument 2 must be a string/);
});
