import assert from "node:assert/strict";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { importedPictures } from "../src/css-pictures.ts";
import { loadPicture } from "../src/picture-files.ts";
import { compileCss } from "../src/css/compile-css.ts";
import { expandDeclaration } from "../src/css/expand-declaration.ts";

const viewBox = (value: string) => expandDeclaration("object-view-box", value);

test("a piece of a picture is an x, y, width and height", () => {
  assert.deepEqual(viewBox("xywh(16px 0 16px 25%)"), [
    [
      "object-view-box",
      {
        view_box: [
          [16, 0],
          [0, 0],
          [16, 0],
          [0, 25],
        ],
      },
    ],
  ]);
  assert.deepEqual(viewBox("inset(10% 4px)"), [
    [
      "object-view-box",
      {
        view_box: [
          [4, 0],
          [0, 10],
          [-8, 100],
          [0, 80],
        ],
      },
    ],
  ]);
  assert.deepEqual(viewBox("none"), [["object-view-box", "none"]]);
  assert.throws(() => viewBox("xywh(0 0 16px)"), /wrong number of values/);
  assert.throws(() => viewBox("rect(0 0 1px 1px)"), /use xywh/);
  assert.throws(() => viewBox("xywh(0 0 1em 1em)"), /cannot read "1em"/);
});

test("border-image expands into the picture, its slices and their widths", () => {
  assert.deepEqual(expandDeclaration("border-image", 'url("frame.png") 12 8 fill / 12px 1 auto'), [
    ["border-image-source", { url: "frame.png" }],
    ["border-image-slice", { list: [12, 8, 12, 8, "fill"] }],
    ["border-image-width", { list: [{ px: 12 }, 1, "auto", 1] }],
  ]);
  assert.deepEqual(expandDeclaration("border-image", "none"), [
    ["border-image-source", "none"],
    ["border-image-slice", { list: [{ pct: 100 }, { pct: 100 }, { pct: 100 }, { pct: 100 }] }],
    ["border-image-width", { list: [1, 1, 1, 1] }],
  ]);
  assert.deepEqual(expandDeclaration("border-image-repeat", "stretch"), []);
});

const border = (value: string) => () => expandDeclaration("border-image", value);

test("border-image rejects what the core cannot draw", () => {
  assert.throws(border("url(a.png) 12 round"), /border-image-repeat: round is part of the CSS/);
  assert.throws(border("url(a.png) 12 / 12px / 4px"), /border-image-outset is part of the CSS/);
  assert.throws(border("url(a.png) 12px"), /not a number of picture pixels/);
  assert.throws(border("url(a.png) -2"), /cannot be negative/);
  assert.throws(border("linear-gradient(red, blue) 12"), /is not a picture/);
  assert.throws(border("url()"), /names no file/);
  assert.throws(() => expandDeclaration("border-image", "none", 3), /needs CSS contract 4/);
});

test("a data URL keeps its semicolon and its case", () => {
  const { table, errors } = compileCss(
    ".a { border-image-source: url(data:image/png;base64,iVBO); color: red; }",
  );
  assert.deepEqual(errors, []);
  assert.deepEqual(table.rules[0].declarations[0], [
    "border-image-source",
    { url: "data:image/png;base64,iVBO" },
  ]);
});

test("a picture next to the style sheet becomes an import, once", () => {
  const { table } = compileCss(`
    .a { border-image-source: url("./frame.png"); }
    .b { border-image-source: url(frame.png); }
    .c { border-image-source: url(host:frame); }
    .d { border-image-source: url("/frame.png"); }
  `);
  const { imports, code } = importedPictures(table, "/ui/src");
  assert.deepEqual(imports, ['import picture0 from "/ui/src/frame.png";']);
  assert.equal(code.match(/"url":picture0/g)?.length, 2);
  assert.match(code, /"url":"host:frame"/);
  assert.match(code, /"url":"frame.png"/);
});

test("an imported picture is a file of the bundle, with a name any package takes", () => {
  const folder = mkdtempSync(join(tmpdir(), "orion-pictures-"));
  const emitted: { fileName: string; source: Uint8Array }[] = [];
  const emitter = { emitFile: (file: (typeof emitted)[number]) => String(emitted.push(file)) };
  const file = join(folder, "Arrow-Down.png");
  try {
    writeFileSync(file, "pixels");
    const code = loadPicture(emitter, file);
    assert.match(emitted[0]?.fileName ?? "", /^pictures\/arrow_down_[\da-f]{8}\.png$/);
    assert.equal(code, `export default ${JSON.stringify(emitted[0]?.fileName)};`);
    assert.equal(loadPicture(emitter, join(folder, "app.css")), undefined);
  } finally {
    rmSync(folder, { recursive: true });
  }
});
