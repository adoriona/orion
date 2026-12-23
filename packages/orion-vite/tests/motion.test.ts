import assert from "node:assert/strict";
import { test } from "node:test";
import { compileCss } from "../src/css/compile-css.ts";
import { expandDeclaration } from "../src/css/expand-declaration.ts";

const valueOf = (prop: string, value: string) => expandDeclaration(prop, value)[0][1];
const messages = (css: string, contract?: number) =>
  compileCss(css, { contract }).errors.map((error) => error.message);

test("a lone translate keeps its shape, the rest is a list of functions", () => {
  assert.deepEqual(valueOf("transform", "translateY(-4px)"), {
    translate: [{ px: 0 }, { px: -4 }],
  });
  assert.deepEqual(valueOf("transform", "translate(50%, 1em)"), {
    translate: [{ pct: 50 }, { em: 1 }],
  });
  assert.deepEqual(valueOf("transform", "none"), { translate: [{ px: 0 }, { px: 0 }] });
  assert.deepEqual(valueOf("transform", "translateX(1px) scale(1.5) scaleX(50%) rotate(0.5turn)"), {
    list: [
      { translate: [{ px: 1 }, { px: 0 }] },
      { call: ["scale", 1.5, 1.5] },
      { call: ["scale", 0.5, 1] },
      { call: ["rotate", 180] },
    ],
  });
});

test("transforms the core does not draw are errors", () => {
  const rejected = [
    ["skewX(4deg)", /skewX\(\) is not supported/],
    ["rotate3d(1, 0, 0, 4deg)", /rotate3d\(\) is not supported/],
    ["rotate(40)", /"40" is not an angle/],
    ["scale(1, 2, 3)", /takes 1 to 2 values/],
    ["scale()", /takes 1 to 2 values/],
    ["scale(2px)", /"2px" is not a number/],
    ["spin", /"spin" is not a supported transform/],
  ] as const;
  for (const [value, error] of rejected)
    assert.throws(() => expandDeclaration("transform", value), error, value);
  assert.throws(() => expandDeclaration("transform", "scale(2)", 3), /needs CSS contract 4/);
  assert.throws(
    () => expandDeclaration("transform", "translateX(1px) translateY(1px)", 3),
    /needs CSS contract 4/,
  );
  assert.doesNotThrow(() => expandDeclaration("transform", "translate(1px, 2px)", 2));
});

const origin = (value: string) => (valueOf("transform-origin", value) as { list: unknown[] }).list;

test("transform-origin names one place on each axis", () => {
  assert.deepEqual(origin("top left"), [{ pct: 0 }, { pct: 0 }]);
  assert.deepEqual(origin("bottom"), [{ pct: 50 }, { pct: 100 }]);
  assert.deepEqual(origin("center left"), [{ pct: 0 }, { pct: 50 }]);
  assert.deepEqual(origin("right 4px"), [{ pct: 100 }, { px: 4 }]);
  for (const value of ["left right", "top bottom", "top 4px", "4px left"])
    assert.throws(() => origin(value), /one place on each axis/, value);
  assert.throws(() => origin("1px 2px 3px"), /1 or 2 values/);
});

const PULSE = "@keyframes pulse { to { opacity: 0.5; } }";

test("animation expands into its lists", () => {
  const css = `.a { animation: pulse 2s ease-in-out 100ms infinite alternate both, none; } ${PULSE}`;
  const { table, errors } = compileCss(css);
  assert.deepEqual(errors, []);
  assert.deepEqual(Object.fromEntries(table.rules[0].declarations), {
    "animation-name": { list: ["pulse", "none"] },
    "animation-duration": { list: [{ ms: 2000 }, { ms: 0 }] },
    "animation-timing-function": {
      list: [{ bezier: [0.42, 0, 0.58, 1] }, { bezier: [0.25, 0.1, 0.25, 1] }],
    },
    "animation-delay": { list: [{ ms: 100 }, { ms: 0 }] },
    "animation-iteration-count": { list: ["infinite", 1] },
    "animation-direction": { list: ["alternate", "normal"] },
    "animation-fill-mode": { list: ["both", "none"] },
    "animation-play-state": { list: ["running", "running"] },
  });
});

test("keyframes are sorted and joined by their offset", () => {
  const { table, errors } = compileCss(`@keyframes blink {
    to, 25% { opacity: 1; animation-timing-function: linear; }
    from { opacity: 0; }
    25% { background: #ff0000; }
  }`);
  assert.deepEqual(errors, []);
  assert.deepEqual(table.keyframes, [
    {
      name: "blink",
      frames: [
        { offset: 0, declarations: [["opacity", 0]] },
        {
          offset: 0.25,
          easing: { bezier: [0, 0, 1, 1] },
          declarations: [
            ["opacity", 1],
            ["background-color", { color: [1, 0, 0, 1] }],
          ],
        },
        { offset: 1, easing: { bezier: [0, 0, 1, 1] }, declarations: [["opacity", 1]] },
      ],
    },
  ]);
});

test("animations report what they cannot do, where it is", () => {
  assert.deepEqual(messages(".a { animation: spin 1s; }"), [
    "animation: this file has no @keyframes spin",
  ]);
  assert.match(messages("@keyframes a { from { width: 1px; } }")[0], /cannot animate "width"/);
  assert.match(messages("@keyframes a { 120% { opacity: 1; } }")[0], /"120%" is not a keyframe/);
  assert.match(messages("@keyframes a { from { opacity: 1; }")[0], /missing }/);
  assert.match(messages("@keyframes { from { opacity: 1; } }")[0], /not a name/);
  assert.match(messages("@media print { .a { color: red; } }")[0], /@media is part of the CSS/);
  assert.match(messages(PULSE, 3)[0], /@keyframes needs CSS contract 4/);
  assert.match(messages(`.a { animation: pulse 1s steps(4); } ${PULSE}`)[0], /not an easing/);
  assert.match(messages(`.a { animation: pulse 1s 1s 1s; } ${PULSE}`)[0], /same thing twice/);
  assert.match(messages(`.a { animation: pulse 1px; } ${PULSE}`)[0], /cannot read "1px"/);
  const { errors } = compileCss("@keyframes a {\n  from {\n    top: 1px;\n  }\n}");
  assert.deepEqual([errors[0].line, errors[0].column], [3, 5]);
});

test("the later of two keyframes blocks in a sheet with other rules is kept too", () => {
  const { table, errors } = compileCss(`${PULSE} .a { color: red; } ${PULSE} .b { color: red; }`);
  assert.deepEqual(errors, []);
  assert.equal(table.rules.length, 2);
  assert.equal(table.keyframes?.length, 2);
});
