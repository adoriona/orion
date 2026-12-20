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
import { type Accessor, createSignal, onCleanup } from "solid-js";

export function useHostState<K extends StateKey>(key: K): Accessor<HostState[K] | undefined> {
  const [value, setValue] = createSignal<HostState[K] | undefined>(getState(key));
  onCleanup(subscribe(key, () => setValue(() => getState(key))));
  return value;
}

export function useHostEvent<K extends EventName>(
  name: K,
  listener: (payload: HostEvents[K]) => void,
): void {
  onCleanup(onEvent(name, listener));
}

export function useHostCommand<K extends CommandName>(
  name: K,
): (args?: CommandArgs<K>) => Promise<CommandResult<K>> {
  return (args?: CommandArgs<K>) => command(name, args);
}
