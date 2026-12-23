import assert from "node:assert/strict";
import { test } from "node:test";
import { expandDeclaration } from "../src/css/expand-declaration.ts";

const value = (prop: string, text: string) => expandDeclaration(prop, text)[0][1];
const failing = (prop: string, text: string, contract?: number) => () =>
  expandDeclaration(prop, text, contract);

test("tracks compile to sizes and calls", () => {
  assert.deepEqual(value("grid-template-columns", "80px 1fr auto 25%"), {
    list: [{ px: 80 }, { fr: 1 }, "auto", { pct: 25 }],
  });
  assert.deepEqual(value("grid-template-columns", "repeat(3, 1fr 2em) fit-content(40px)"), {
    list: [
      { call: ["repeat", 3, { list: [{ fr: 1 }, { em: 2 }] }] },
      { call: ["fit-content", { px: 40 }] },
    ],
  });
  assert.deepEqual(value("grid-template-columns", "repeat(auto-fill, minmax(80px, 1fr))"), {
    list: [
      { call: ["repeat", "auto-fill", { list: [{ call: ["minmax", { px: 80 }, { fr: 1 }] }] }] },
    ],
  });
  assert.deepEqual(value("grid-template-rows", "none"), { list: [] });
  assert.deepEqual(value("grid-auto-rows", "min-content"), { list: ["min-content"] });
  assert.equal(value("grid-auto-flow", "dense column"), "column dense");
});

test("grid lines are numbers and spans", () => {
  assert.deepEqual(expandDeclaration("grid-column", "1 / span 2"), [
    ["grid-column-start", 1],
    ["grid-column-end", { call: ["span", 2] }],
  ]);
  assert.deepEqual(expandDeclaration("grid-row", "-1"), [
    ["grid-row-start", -1],
    ["grid-row-end", "auto"],
  ]);
  assert.deepEqual(expandDeclaration("grid-area", "1 / 2 / 3"), [
    ["grid-row-start", 1],
    ["grid-column-start", 2],
    ["grid-row-end", 3],
    ["grid-column-end", "auto"],
  ]);
  assert.deepEqual(expandDeclaration("place-items", "center stretch"), [
    ["align-items", "center"],
    ["justify-items", "stretch"],
  ]);
});

test("grid rejects what the core cannot lay out", () => {
  assert.throws(failing("grid-template-columns", "[start] 1fr"), /named grid lines is part of/);
  assert.throws(failing("grid-template-columns", "minmax(1fr, 2fr)"), /is not a track size here/);
  assert.throws(failing("grid-template-columns", "repeat(auto-fit, 1fr)"), /need tracks with a/);
  assert.throws(
    failing("grid-template-columns", "repeat(auto-fit, 20px) auto"),
    /need tracks with a/,
  );
  assert.throws(failing("grid-template-columns", "repeat(0, 1fr)"), /"0" is not a count/);
  assert.throws(failing("grid-template-columns", "-4px"), /cannot be negative/);
  assert.throws(failing("grid-column", "title"), /"title" is not a grid line/);
  assert.throws(failing("grid-row", "0"), /"0" is not a grid line/);
  assert.throws(failing("grid", "auto / 1fr"), /grid is part of the CSS contract/);
  assert.throws(failing("grid-column", "1", 3), /grid-column needs CSS contract 4/);
});

test("each side of a border has its own width, colour and style", () => {
  const red = { color: [1, 0, 0, 1] };
  const white = { color: [1, 1, 1, 1] };
  assert.deepEqual(expandDeclaration("border-bottom", "2px solid red"), [
    ["border-bottom-width", { px: 2 }],
    ["border-bottom-color", red],
  ]);
  assert.deepEqual(expandDeclaration("border-left", "none"), [["border-left-width", { px: 0 }]]);
  assert.deepEqual(expandDeclaration("border-color", "red"), [["border-color", red]]);
  assert.deepEqual(expandDeclaration("border-color", "red white"), [
    ["border-top-color", red],
    ["border-right-color", white],
    ["border-bottom-color", red],
    ["border-left-color", white],
  ]);
  assert.deepEqual(expandDeclaration("border-style", "solid none"), [
    ["border-right-width", { px: 0 }],
    ["border-left-width", { px: 0 }],
  ]);
  assert.throws(failing("border-top", "2px dashed red"), /dashed is not supported; only solid/);
  assert.throws(failing("border-color", "red white", 3), /border-top-color needs CSS contract 4/);
  assert.equal(expandDeclaration("border", "2px solid red", 0).length, 5);
});

test("layers, line breaks and cut texts", () => {
  assert.equal(value("z-index", "-2"), -2);
  assert.equal(value("z-index", "auto"), "auto");
  assert.throws(failing("z-index", "1.5"), /not a whole number or auto/);
  assert.equal(value("white-space", "pre-line"), "pre-line");
  assert.throws(failing("white-space", "break-spaces"), /"break-spaces" is not supported/);
  assert.equal(value("text-overflow", "ellipsis"), "ellipsis");
});

test("a box can let the pointer through", () => {
  assert.equal(value("pointer-events", "none"), "none");
  assert.throws(failing("pointer-events", "visible"), /"visible" is not supported/);
  assert.throws(failing("pointer-events", "none", 3), /pointer-events needs CSS contract 4/);
});

test("a picture keeps its pixels", () => {
  assert.equal(value("image-rendering", "pixelated"), "pixelated");
  assert.throws(failing("image-rendering", "crisp-edges"), /"crisp-edges" is not supported/);
});
