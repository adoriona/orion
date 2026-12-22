type Fields = Record<string, unknown>;

const isObject = (value: unknown): value is Fields => typeof value === "object" && value !== null;

/**
 * `next`, with every part that equals the same part of `previous` replaced by it, so a value keeps
 * its identity until it really changes. Both are JSON values; `next` may be written to.
 */
export function reuse<T>(previous: unknown, next: T): T {
  if (previous === next) return next;
  if (!isObject(previous) || !isObject(next)) return next;
  if (Array.isArray(previous) !== Array.isArray(next)) return next;
  const keys = Object.keys(next);
  let same = keys.length === Object.keys(previous).length;
  for (const key of keys) {
    const part = reuse(previous[key], next[key]);
    if (part !== previous[key]) same = false;
    (next as Fields)[key] = part;
  }
  return same ? (previous as T) : next;
}
