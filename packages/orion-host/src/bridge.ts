export const COMMAND_GLOBAL = "__orionHostCommand";
export const DELIVER_GLOBAL = "__orionHostDeliver";

export type SendCommand = (id: number, name: string, args: string) => void;
export type Deliver = (batch: string) => void;

interface BridgeGlobals {
  [COMMAND_GLOBAL]?: SendCommand;
  [DELIVER_GLOBAL]?: Deliver;
}

export const bridgeGlobals = globalThis as typeof globalThis & BridgeGlobals;
