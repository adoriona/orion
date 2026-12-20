import { applyReplies } from "./commands.ts";
import { applyEvents } from "./events.ts";
import { applyState } from "./store.ts";
import type { Batch } from "./types.ts";

export function deliver(json: string): void {
  const batch = JSON.parse(json) as Batch;
  applyState(batch.s);
  applyEvents(batch.e);
  applyReplies(batch.r);
}
