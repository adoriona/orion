import { bridgeGlobals, DELIVER_GLOBAL } from "./bridge.ts";
import { deliver } from "./deliver.ts";

export type {
  CommandArgs,
  CommandName,
  CommandResult,
  EventName,
  HostCommands,
  HostEvents,
  HostState,
  StateKey,
} from "./types.ts";
export { getState, stateReader, subscribe, type Select } from "./store.ts";
export { reuse } from "./reuse.ts";
export { onEvent } from "./events.ts";
export { command } from "./commands.ts";
export { deliver } from "./deliver.ts";

bridgeGlobals[DELIVER_GLOBAL] = deliver;
