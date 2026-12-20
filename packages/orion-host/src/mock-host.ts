import { bridgeGlobals, COMMAND_GLOBAL } from "./bridge.ts";
import { deliver } from "./deliver.ts";
import {
  noMockHandler,
  unknownCommand,
  unknownEvent,
  unknownMockModule,
  unknownState,
} from "./messages.ts";
import type { AnyMock, MockHost } from "./mock-types.ts";
import { type SchemaChecks, schemaChecks } from "./schema-check.ts";
import type { Batch, Reply } from "./types.ts";

const KEY_SEPARATOR = ".";

type Handler = (args: unknown, host: MockHost) => unknown;

function emptyBatch(): Batch {
  return { s: {}, e: [], r: [] };
}

function lookup<T>(map: Map<string, T>, key: string, message: (key: string) => string): T {
  const value = map.get(key);
  if (value === undefined) throw new Error(message(key));
  return value;
}

export function connectMocks(schema: unknown, mocks: AnyMock[]): MockHost {
  const checks: SchemaChecks = schemaChecks(schema as { version?: unknown; modules?: unknown });
  const values = new Map<string, unknown>();
  const handlers = new Map<string, Handler>();
  let batch = emptyBatch();
  let scheduled = false;

  const flush = () => {
    scheduled = false;
    const sent = batch;
    batch = emptyBatch();
    deliver(JSON.stringify(sent));
  };
  const schedule = () => {
    if (scheduled) return;
    scheduled = true;
    queueMicrotask(flush);
  };
  const reply = (entry: Reply) => {
    batch.r.push(entry);
    schedule();
  };

  const host: MockHost = {
    get: (key) => values.get(key) as never,
    set(key, value) {
      lookup(checks.state, key, unknownState)(value, key);
      values.set(key, value);
      batch.s[key] = value;
      schedule();
    },
    emit(name, payload) {
      lookup(checks.events, name, unknownEvent)(payload, name);
      batch.e.push([name, payload]);
      schedule();
    },
  };

  async function run(id: number, name: string, argsJson: string): Promise<void> {
    try {
      const command = lookup(checks.commands, name, unknownCommand);
      const args = JSON.parse(argsJson) as unknown;
      command.args(args, name);
      const handler = lookup(handlers, name, noMockHandler);
      const result = await handler(args, host);
      command.result(result, name);
      reply([id, true, result]);
    } catch (error) {
      reply([id, false, error instanceof Error ? error.message : String(error)]);
    }
  }

  for (const mock of mocks) {
    const prefix = mock.module + KEY_SEPARATOR;
    const known = [...checks.state.keys(), ...checks.commands.keys()].some((key) =>
      key.startsWith(prefix),
    );
    if (!known) throw new Error(unknownMockModule(mock.module));
    for (const [key, value] of Object.entries(mock.state))
      host.set((prefix + key) as never, value as never);
    for (const [key, handler] of Object.entries(mock.commands ?? {})) {
      handlers.set(prefix + key, handler as Handler);
    }
  }
  bridgeGlobals[COMMAND_GLOBAL] = (id, name, args) => void run(id, name, args);
  for (const mock of mocks) mock.start?.(host);
  return host;
}
