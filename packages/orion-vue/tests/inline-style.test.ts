import { type OrionElement, type StyleProps, takeOps } from "@adoriona/orion-dom";
import assert from "node:assert/strict";
import { test } from "node:test";
import { createApp, h, nextTick, onMounted, ref, shallowRef } from "../src/index.ts";

const sent = () =>
  (JSON.parse(takeOps() ?? "[]") as unknown[][])
    .filter(([name]) => name === "y")
    .map((op) => op.slice(2));

test("the style prop sends only what changed", async () => {
  const style = shallowRef<StyleProps | StyleProps[]>({ width: "40%", opacity: 1 });
  const app = createApp({ render: () => h("div", { style: style.value }) });
  app.mount();
  assert.deepEqual(sent(), [
    ["width", { pct: 40 }],
    ["opacity", 1],
  ]);
  style.value = [{ width: "41%" }, "min-width: 4px"];
  await nextTick();
  assert.deepEqual(sent(), [
    ["opacity", null],
    ["width", { pct: 41 }],
    ["min-width", { px: 4 }],
  ]);
  app.unmount();
});

test("a template ref is the element itself, with its style", () => {
  const box = ref<OrionElement>();
  const app = createApp({
    setup() {
      onMounted(() => (box.value!.style.transform = "translateX(3px)"));
      return () => h("div", { ref: box });
    },
  });
  app.mount();
  assert.deepEqual(sent(), [["transform", { translate: [{ px: 3 }, { px: 0 }] }]]);
  app.unmount();
});
