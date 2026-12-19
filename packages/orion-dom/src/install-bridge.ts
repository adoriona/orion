import { bridgeGlobals, DISPATCH_GLOBAL, TAKE_OPS_GLOBAL } from "./bridge.ts";
import { dispatch } from "./dispatch.ts";
import { takeOps } from "./op-queue.ts";

export function installBridge(): void {
  bridgeGlobals[TAKE_OPS_GLOBAL] = takeOps;
  bridgeGlobals[DISPATCH_GLOBAL] = dispatch;
}
