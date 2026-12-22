import { deliver } from "@adoriona/orion-host";
import assert from "node:assert/strict";
import { test } from "node:test";
import { effectScope, useHostState, watchEffect } from "../src/index.ts";

const key = "team.status" as never;
const send = (value: unknown) =>
  deliver(JSON.stringify({ s: { "team.status": value }, e: [], r: [] }));
const settle = () => new Promise((resolve) => setTimeout(resolve, 5));
const leadHp = (value: unknown) => (value as { lead: { hp: number } } | undefined)?.lead.hp ?? 0;

test("a ref with a selector changes only for what it picks", async () => {
  send({ lead: { hp: 1 }, reserve: { hp: 5 } });
  const shown: number[] = [];
  const scope = effectScope();
  scope.run(() => {
    const hp = useHostState(key, leadHp);
    watchEffect(() => shown.push(hp.value));
  });
  send({ lead: { hp: 1 }, reserve: { hp: 6 } });
  await settle();
  assert.deepEqual(shown, [1]);
  send({ lead: { hp: 2 }, reserve: { hp: 6 } });
  await settle();
  assert.deepEqual(shown, [1, 2]);
  scope.stop();
});
