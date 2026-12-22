import { reuse } from "./reuse.ts";
import type { HostState, StateKey } from "./types.ts";

type Listener = () => void;

/** Picks what a component needs of a state value. */
export type Select<K extends StateKey, T> = (value: HostState[K] | undefined) => T;

const values = new Map<string, unknown>();
const listeners = new Map<string, Set<Listener>>();

export function getState<K extends StateKey>(key: K): HostState[K] | undefined {
  return values.get(key) as HostState[K] | undefined;
}

/**
 * Reads a state value again and again: what `select` picks (or the whole value) keeps its identity
 * while it is equal to what was read before.
 */
export function stateReader<K extends StateKey>(key: K): <T>(select?: Select<K, T>) => T {
  let last: unknown;
  return <T>(select?: Select<K, T>): T => {
    const value = getState(key);
    last = select ? reuse(last, select(value)) : value;
    return last as T;
  };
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
  const changed: string[] = [];
  for (const key of Object.keys(changes)) {
    const previous = values.get(key);
    const value = reuse(previous, changes[key]);
    if (value === previous && values.has(key)) continue;
    values.set(key, value);
    changed.push(key);
  }
  for (const key of changed) {
    for (const listener of listeners.get(key) ?? []) listener();
  }
}
