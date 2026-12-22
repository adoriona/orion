import { deliver } from "@adoriona/orion-host";
import assert from "node:assert/strict";
import { test } from "node:test";
import { createEffect, createRoot } from "solid-js";
import { useHostState } from "../src/index.ts";

const key = "team.status" as never;
const send = (value: unknown) =>
  deliver(JSON.stringify({ s: { "team.status": value }, e: [], r: [] }));
const leadHp = (value: unknown) => (value as { lead: { hp: number } } | undefined)?.lead.hp ?? 0;

test("a signal with a selector changes only for what it picks", () => {
  send({ lead: { hp: 1 }, reserve: { hp: 5 } });
  const shown: number[] = [];
  const leave = createRoot((dispose) => {
    const hp = useHostState(key, leadHp);
    createEffect(() => shown.push(hp()));
    return dispose;
  });
  send({ lead: { hp: 1 }, reserve: { hp: 6 } });
  assert.deepEqual(shown, [1]);
  send({ lead: { hp: 2 }, reserve: { hp: 6 } });
  assert.deepEqual(shown, [1, 2]);
  leave();
});
