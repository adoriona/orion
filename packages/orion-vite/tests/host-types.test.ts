import assert from "node:assert/strict";
import { test } from "node:test";
import { hostTypes, tsType } from "../src/host-types.ts";

test("maps schema types to TypeScript", () => {
  assert.equal(tsType("number"), "number");
  assert.equal(tsType("string?"), "string | null");
  assert.equal(tsType(["string?"]), "(string | null)[]");
  assert.equal(
    tsType({ slot: "number", "two words": "boolean" }),
    '{ slot: number; "two words": boolean }',
  );
  assert.equal(tsType({}), "Record<string, never>");
  assert.throws(() => tsType("int"), /unknown type "int"/);
});

test("augments the host module with state, events and commands", () => {
  const text = hostTypes({
    modules: {
      player: {
        state: { hp: "number" },
        events: { hit: { amount: "number" } },
        commands: { heal: { args: { amount: "number" }, result: "number" } },
      },
    },
  });
  assert.match(text, /declare module "@adoriona\/orion-host" \{/);
  assert.match(text, /"player\.hp": number;/);
  assert.match(text, /"player\.hit": \{ amount: number \};/);
  assert.match(text, /"player\.heal": \{ args: \{ amount: number \}; result: number \};/);
});
