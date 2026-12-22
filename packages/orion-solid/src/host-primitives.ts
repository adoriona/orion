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
import { type Accessor, createSignal, onCleanup } from "solid-js";

/** With `select`, the signal changes only when what it picks changes. */
export function useHostState<K extends StateKey, T = HostState[K] | undefined>(
  key: K,
  select?: Select<K, T>,
): Accessor<T> {
  const read = stateReader(key);
  const [value, setValue] = createSignal<T>(read(select));
  onCleanup(subscribe(key, () => setValue(() => read(select))));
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
