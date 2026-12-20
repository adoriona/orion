import {
  command,
  getState,
  onEvent,
  subscribe,
  type CommandArgs,
  type CommandName,
  type CommandResult,
  type EventName,
  type HostEvents,
  type HostState,
  type StateKey,
} from "@adoriona/orion-host";
import { onScopeDispose, type ShallowRef, shallowRef } from "@vue/runtime-core";

export function useHostState<K extends StateKey>(
  key: K,
): Readonly<ShallowRef<HostState[K] | undefined>> {
  const value = shallowRef<unknown>(getState(key));
  onScopeDispose(
    subscribe(key, () => {
      value.value = getState(key);
    }),
  );
  return value as ShallowRef<HostState[K] | undefined>;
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
