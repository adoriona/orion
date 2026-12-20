import { bridgeGlobals, COMMAND_GLOBAL } from "./bridge.ts";
import { commandFailed, NO_HOST } from "./messages.ts";
import type { CommandArgs, CommandName, CommandResult, Reply } from "./types.ts";

interface Pending {
  name: string;
  resolve: (value: unknown) => void;
  reject: (error: Error) => void;
}

const NO_ARGS = {};

const pending = new Map<number, Pending>();
let nextId = 1;

export function command<K extends CommandName>(
  name: K,
  args: CommandArgs<K> = NO_ARGS as CommandArgs<K>,
): Promise<CommandResult<K>> {
  const send = bridgeGlobals[COMMAND_GLOBAL];
  if (!send) return Promise.reject(new Error(NO_HOST));
  const id = nextId++;
  return new Promise((resolve, reject) => {
    pending.set(id, { name, resolve: resolve as (value: unknown) => void, reject });
    send(id, name, JSON.stringify(args));
  });
}

export function applyReplies(replies: Reply[]): void {
  for (const [id, ok, value] of replies) {
    const call = pending.get(id);
    if (!call) continue;
    pending.delete(id);
    if (ok) call.resolve(value);
    else call.reject(new Error(commandFailed(call.name, value)));
  }
}
