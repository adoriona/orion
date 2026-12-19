import type { Dispatch, TakeOps } from "./event-types.ts";

export const TAKE_OPS_GLOBAL = "__orionTakeOps";
export const DISPATCH_GLOBAL = "__orionDispatch";
export const STYLES_GLOBAL = "__orionStyles";
export const STYLES_DIRTY_GLOBAL = "__orionStylesDirty";

interface BridgeGlobals {
  [TAKE_OPS_GLOBAL]?: TakeOps;
  [DISPATCH_GLOBAL]?: Dispatch;
  [STYLES_GLOBAL]?: Map<string, unknown>;
  [STYLES_DIRTY_GLOBAL]?: Set<string>;
}

export const bridgeGlobals = globalThis as typeof globalThis & BridgeGlobals;
