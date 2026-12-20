import type { PreviewProbes } from "./preview-probes.ts";

export const TAKE_OPS_GLOBAL = "__orionTakeOps";
export const DISPATCH_GLOBAL = "__orionDispatch";
export const PREVIEW_GLOBAL = "__orionPreview";
export const CSS_ERRORS_GLOBAL = "__orionCssErrors";

interface BridgeGlobals {
  [TAKE_OPS_GLOBAL]?: () => string | null;
  [DISPATCH_GLOBAL]?: (id: number, type: string, x: number, y: number, value?: string) => void;
  [CSS_ERRORS_GLOBAL]?: (file: string, text: string | null) => void;
}

declare global {
  interface Window {
    [PREVIEW_GLOBAL]?: PreviewProbes;
  }
}

export const bridgeGlobals = globalThis as typeof globalThis & BridgeGlobals;
