import { deliver } from "@adoriona/orion-host";
import assert from "node:assert/strict";
import { test } from "node:test";
import { setImmediate } from "node:timers/promises";
import { createElement } from "react";
import { createRoot, useHostState } from "../src/index.ts";

const key = "team.status" as never;
const send = (value: unknown) =>
  deliver(JSON.stringify({ s: { "team.status": value }, e: [], r: [] }));
// Turns of the event loop, not milliseconds: on a busy machine a timer can beat the render.
const TURNS = 20;
const settle = async () => {
  for (let turn = 0; turn < TURNS; turn++) await setImmediate();
};
const leadHp = (value: unknown) => (value as { lead: { hp: number } } | undefined)?.lead.hp ?? 0;

test("a component with a selector renders again only for what it picks", async () => {
  send({ lead: { hp: 1 }, reserve: { hp: 5 } });
  const shown: number[] = [];
  function Lead() {
    shown.push(useHostState(key, leadHp));
    return null;
  }
  const root = createRoot();
  root.render(createElement(Lead));
  await settle();
  send({ lead: { hp: 1 }, reserve: { hp: 6 } });
  await settle();
  assert.deepEqual(shown, [1]);
  send({ lead: { hp: 2 }, reserve: { hp: 6 } });
  await settle();
  assert.deepEqual(shown, [1, 2]);
  root.unmount();
});
