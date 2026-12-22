import assert from "node:assert/strict";
import { fileURLToPath } from "node:url";
import { test } from "node:test";
import { emitBundleAssets } from "../src/bundle-assets.ts";
import { fontNames } from "../src/font-file.ts";
import { readFonts } from "../src/fonts.ts";

const FONTS = fileURLToPath(new URL("../../fonts", import.meta.url));

test("a font takes its family and weight from the file, unless the config names them", () => {
  const files = ["NotoSans-Regular.ttf", "NotoSans-Bold.ttf", "NotoSansThai-Regular.ttf"];
  assert.deepEqual(
    readFonts(files, FONTS).map(({ family, weight }) => [family, weight]),
    [
      ["Noto Sans", 400],
      ["Noto Sans", 700],
      ["Noto Sans Thai", 400],
    ],
  );
  const [named] = readFonts([{ file: files[1], family: "Titles", weight: 900 }], FONTS);
  assert.deepEqual(named, { file: files[1], family: "Titles", weight: 900 });
});

test("a file that is not a font is refused", () => {
  assert.equal(fontNames(new Uint8Array(4)), undefined);
  assert.throws(() => readFonts(["OFL.txt"], FONTS), /OFL.txt.*is not a TrueType or OpenType font/);
});

const manifestFonts = (contract: number): unknown => {
  let source = "";
  const emitFile = (file: { fileName: string; source: string | Uint8Array }) => {
    if (file.fileName === "orion.json") source = String(file.source);
    return file.fileName;
  };
  const fonts = readFonts(["NotoSans-Bold.ttf"], FONTS);
  emitBundleAssets({ emitFile }, { fonts, contract }, FONTS, []);
  return JSON.parse(source).fonts;
};

test("the manifest names each font, or only its file for an older runtime", () => {
  const file = "fonts/NotoSans-Bold.ttf";
  assert.deepEqual(manifestFonts(3), [{ file, family: "Noto Sans", weight: 700 }]);
  assert.deepEqual(manifestFonts(2), [file]);
});
