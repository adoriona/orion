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
import { useCallback, useEffect, useMemo, useRef, useSyncExternalStore } from "react";

/** With `select`, the component renders again only when what it picks changes. */
export function useHostState<K extends StateKey, T = HostState[K] | undefined>(
  key: K,
  select?: Select<K, T>,
): T {
  const listen = useCallback((notify: () => void) => subscribe(key, notify), [key]);
  const read = useMemo(() => stateReader(key), [key]);
  return useSyncExternalStore(listen, () => read(select));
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
