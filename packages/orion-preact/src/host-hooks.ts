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
import { useCallback, useEffect, useLayoutEffect, useRef, useState } from "preact/hooks";

export function useHostState<K extends StateKey>(key: K): HostState[K] | undefined {
  const [, setVersion] = useState(0);
  useLayoutEffect(() => subscribe(key, () => setVersion((version) => version + 1)), [key]);
  return getState(key);
}

export function useHostEvent<K extends EventName>(
  name: K,
  listener: (payload: HostEvents[K]) => void,
): void {
  const listenerRef = useRef(listener);
  useEffect(() => {
    listenerRef.current = listener;
  });
  useEffect(() => onEvent(name, (payload) => listenerRef.current(payload)), [name]);
}

export function useHostCommand<K extends CommandName>(
  name: K,
): (args?: CommandArgs<K>) => Promise<CommandResult<K>> {
  return useCallback((args?: CommandArgs<K>) => command(name, args), [name]);
}
