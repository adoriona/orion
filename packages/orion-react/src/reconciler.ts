import Reconciler from "react-reconciler";
import { setEventWrapper } from "@adoriona/orion-dom";
import { hostConfig } from "./host-config.ts";
import { runWithEventPriority } from "./update-priority.ts";

// The config covers what React 19.3 reads; the published typings lag behind the reconciler.
export const reconciler = Reconciler(hostConfig as unknown as Parameters<typeof Reconciler>[0]);

setEventWrapper(runWithEventPriority);

reconciler.injectIntoDevTools();
