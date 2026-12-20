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
import { useCallback, useEffect, useRef, useSyncExternalStore } from "react";

export function useHostState<K extends StateKey>(key: K): HostState[K] | undefined {
  const listen = useCallback((notify: () => void) => subscribe(key, notify), [key]);
  return useSyncExternalStore(listen, () => getState(key));
}

export function useHostEvent<K extends EventName>(
  name: K,
  listener: (payload: HostEvents[K]) => void,
): void {
  const latest = useRef(listener);
  useEffect(() => {
    latest.current = listener;
  });
  useEffect(() => onEvent(name, (payload) => latest.current(payload)), [name]);
}

export function useHostCommand<K extends CommandName>(
  name: K,
): (args?: CommandArgs<K>) => Promise<CommandResult<K>> {
  return useCallback((args?: CommandArgs<K>) => command(name, args), [name]);
}
