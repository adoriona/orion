import type { OrionPreview } from "../wasm/orion_wasm.js";

export const TAKE_OPS_GLOBAL = "__orionTakeOps";
export const DISPATCH_GLOBAL = "__orionDispatch";
export const PREVIEW_GLOBAL = "__orionPreview";

interface BridgeGlobals {
  [TAKE_OPS_GLOBAL]?: () => string | null;
  [DISPATCH_GLOBAL]?: (id: number, type: string, x: number, y: number) => void;
}

declare global {
  interface Window {
    [PREVIEW_GLOBAL]?: OrionPreview;
  }
}

export const bridgeGlobals = globalThis as typeof globalThis & BridgeGlobals;
