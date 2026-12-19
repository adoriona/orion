import type { Op } from "./op-codes.ts";
import { takeDirtyStyleOps } from "./style-sheets.ts";

let queue: Op[] = [];

export function queueOp(op: Op): void {
  queue.push(op);
}

export function takeOps(): string | null {
  const styles = takeDirtyStyleOps();
  if (styles.length > 0) queue = styles.concat(queue);
  if (queue.length === 0) return null;
  const batch = JSON.stringify(queue);
  queue = [];
  return batch;
}
