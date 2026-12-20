import type { HostState, StateKey } from "./types.ts";

type Listener = () => void;

const values = new Map<string, unknown>();
const listeners = new Map<string, Set<Listener>>();

export function getState<K extends StateKey>(key: K): HostState[K] | undefined {
  return values.get(key) as HostState[K] | undefined;
}

export function subscribe(key: StateKey, listener: Listener): () => void {
  let set = listeners.get(key);
  if (!set) {
    set = new Set();
    listeners.set(key, set);
  }
  set.add(listener);
  return () => set.delete(listener);
}

export function applyState(changes: Record<string, unknown>): void {
  const keys = Object.keys(changes);
  for (const key of keys) values.set(key, changes[key]);
  for (const key of keys) {
    for (const listener of listeners.get(key) ?? []) listener();
  }
}
