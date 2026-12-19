import { bridgeGlobals, STYLES_DIRTY_GLOBAL, STYLES_GLOBAL } from "./bridge.ts";
import { type Op, OP_STYLE_SHEET } from "./op-codes.ts";

export function setStyleSheet(key: string, table: unknown): void {
  (bridgeGlobals[STYLES_GLOBAL] ??= new Map()).set(key, table);
  (bridgeGlobals[STYLES_DIRTY_GLOBAL] ??= new Set()).add(key);
}

export function takeDirtyStyleOps(): Op[] {
  const dirty = bridgeGlobals[STYLES_DIRTY_GLOBAL];
  if (!dirty || dirty.size === 0) return [];
  const styles = bridgeGlobals[STYLES_GLOBAL]!;
  const ops: Op[] = [...dirty].map((key) => [OP_STYLE_SHEET, key, styles.get(key)]);
  dirty.clear();
  return ops;
}
