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
import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from "preact/hooks";

/** With `select`, the component renders again only when what it picks changes. */
export function useHostState<K extends StateKey, T = HostState[K] | undefined>(
  key: K,
  select?: Select<K, T>,
): T {
  const [, setVersion] = useState(0);
  const read = useMemo(() => stateReader(key), [key]);
  const picked = read(select);
  const shownRef = useRef({ select, picked });
  useLayoutEffect(() => {
    shownRef.current = { select, picked };
  });
  useLayoutEffect(
    () =>
      subscribe(key, () => {
        if (read(shownRef.current.select) !== shownRef.current.picked)
          setVersion((count) => count + 1);
      }),
    [key, read],
  );
  return picked;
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
