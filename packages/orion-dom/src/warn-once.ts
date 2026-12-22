import { withLogPrefix } from "./messages.ts";

const warned = new Set<string>();

export function warnOnce(topic: string, message: string): void {
  if (warned.has(topic)) return;
  warned.add(topic);
  console.warn(withLogPrefix(message));
}
