import {
  command,
  onEvent,
  stateReader,
  subscribe,
  type CommandArgs,
  type CommandName,
  type CommandResult,
  type EventName,
  type HostEvents,
  type HostState,
  type Select,
  type StateKey,
} from "@adoriona/orion-host";
import { onScopeDispose, type ShallowRef, shallowRef } from "@vue/runtime-core";

/** With `select`, the ref changes only when what it picks changes. */
export function useHostState<K extends StateKey, T = HostState[K] | undefined>(
  key: K,
  select?: Select<K, T>,
): Readonly<ShallowRef<T>> {
  const read = stateReader(key);
  const value = shallowRef<unknown>(read(select));
  onScopeDispose(
    subscribe(key, () => {
      value.value = read(select);
    }),
  );
  return value as ShallowRef<T>;
}

export function useHostEvent<K extends EventName>(
  name: K,
  listener: (payload: HostEvents[K]) => void,
): void {
  onScopeDispose(onEvent(name, listener));
}

export function useHostCommand<K extends CommandName>(
  name: K,
): (args?: CommandArgs<K>) => Promise<CommandResult<K>> {
  return (args?: CommandArgs<K>) => command(name, args);
}
