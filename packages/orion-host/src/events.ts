import type { EventName, HostEvents } from "./types.ts";

type EventListener<K extends EventName> = (payload: HostEvents[K]) => void;

const listeners = new Map<string, Set<(payload: unknown) => void>>();

export function onEvent<K extends EventName>(name: K, listener: EventListener<K>): () => void {
  let set = listeners.get(name);
  if (!set) {
    set = new Set();
    listeners.set(name, set);
  }
  const untyped = listener as (payload: unknown) => void;
  set.add(untyped);
  return () => set.delete(untyped);
}

export function applyEvents(events: [string, unknown][]): void {
  for (const [name, payload] of events) {
    for (const listener of listeners.get(name) ?? []) listener(payload);
  }
}
