import assert from "node:assert/strict";
import { test } from "node:test";
import {
  command,
  deliver,
  getState,
  onEvent,
  reuse,
  stateReader,
  subscribe,
} from "../src/index.ts";
import { connectMocks, defineMock, type MockHost, schemaChecks } from "../src/mock.ts";

const SCHEMA = {
  version: 0,
  modules: {
    player: {
      state: { hp: "number", title: "string?" },
      events: { hit: { amount: "number" } },
      commands: { heal: { args: { amount: "number" }, result: "number" } },
    },
  },
};

const tick = () => new Promise((resolve) => setTimeout(resolve, 0));
const anyKey = (key: string) => key as never;

test("schema checks reject unknown types and wrong values", () => {
  assert.throws(() => schemaChecks({ version: 0, modules: { m: { state: { k: "int" } } } }));
  assert.throws(() => schemaChecks({ version: 3, modules: {} }));
  const checks = schemaChecks(SCHEMA);
  assert.throws(() => checks.state.get("player.hp")?.("full", "player.hp"), /does not match/);
  assert.doesNotThrow(() => checks.state.get("player.title")?.(null, "player.title"));
});

test("a value that arrives again keeps its unchanged parts", () => {
  const before = { hp: 3, bag: [{ id: 1 }, { id: 2 }], place: { x: 1 } };
  assert.equal(reuse(before, structuredClone(before)), before);
  const after = reuse(before, { hp: 3, bag: [{ id: 1 }, { id: 9 }], place: { x: 1 } });
  assert.notEqual(after, before);
  assert.equal(after.bag[0], before.bag[0]);
  assert.notEqual(after.bag[1], before.bag[1]);
  assert.equal(after.place, before.place);
  assert.deepEqual(reuse({ a: 1, b: 2 }, { a: 1 }), { a: 1 });
  assert.deepEqual(reuse([1, 2], [1]), [1]);
  assert.deepEqual(reuse({ 0: "a" }, ["a"]), ["a"]);
  assert.equal(reuse({ a: null }, null), null);
});

const teamKey = anyKey("team.status");
const lead = (value: unknown) => (value as { lead: { hp: number } }).lead;
const copiedLead = (value: unknown) => ({ ...lead(value) });
const sendTeam = (value: unknown) =>
  deliver(JSON.stringify({ s: { "team.status": value }, e: [], r: [] }));

test("subscribers hear only what changed, selectors only what they pick", () => {
  let notified = 0;
  const leave = subscribe(teamKey, () => notified++);
  sendTeam({ lead: { hp: 1 }, reserve: { hp: 5 } });
  const read = stateReader(teamKey);
  const readCopy = stateReader(teamKey);
  const picked = read(lead);
  const copy = readCopy(copiedLead);
  sendTeam({ lead: { hp: 1 }, reserve: { hp: 5 } });
  assert.equal(notified, 1);
  sendTeam({ lead: { hp: 1 }, reserve: { hp: 6 } });
  assert.equal(notified, 2);
  assert.equal(read(lead), picked);
  assert.equal(readCopy(copiedLead), copy);
  sendTeam({ lead: { hp: 2 }, reserve: { hp: 6 } });
  assert.deepEqual(read(lead), { hp: 2 });
  leave();
});

test("mocks feed state, events and command replies through the bridge", async () => {
  const mock = defineMock(anyKey("player"), {
    state: { hp: 10, title: null } as never,
    commands: {
      heal: (args: { amount: number }, host: MockHost) => {
        const hp = Number(host.get(anyKey("player.hp"))) + args.amount;
        host.set(anyKey("player.hp"), hp as never);
        return hp;
      },
    } as never,
  });
  const host = connectMocks(SCHEMA, [mock]);
  let notified = 0;
  subscribe(anyKey("player.hp"), () => notified++);
  await tick();
  assert.equal(getState(anyKey("player.hp")), 10);

  const hits: unknown[] = [];
  onEvent(anyKey("player.hit"), (payload) => hits.push(payload));
  host.emit(anyKey("player.hit"), { amount: 2 } as never);

  const healed = await (command as (n: string, a: unknown) => Promise<unknown>)("player.heal", {
    amount: 5,
  });
  await tick();
  assert.equal(healed, 15);
  assert.equal(getState(anyKey("player.hp")), 15);
  assert.deepEqual(hits, [{ amount: 2 }]);
  assert.ok(notified >= 2);

  const call = command as (n: string, a: unknown) => Promise<unknown>;
  await assert.rejects(call("player.fly", {}), /not in the host schema/);
  await assert.rejects(call("player.heal", { amount: "lots" }), /does not match/);
});
