import { createContext } from "react";
import type { OrionNode } from "@adoriona/orion-dom";
import { hostMutations } from "./host-mutations.ts";
import {
  getCurrentUpdatePriority,
  resolveUpdatePriority,
  setCurrentUpdatePriority,
} from "./update-priority.ts";

const RENDERER_PACKAGE = "@adoriona/orion-react";
const RENDERER_VERSION = "0.0.1";
const NO_TIMEOUT = -1;
const NO_EVENT_TIMESTAMP = -1.1;

const bindToConsole = (methodName: keyof Console, args: unknown[], badgeName: string) =>
  (Function.prototype.bind as (this: unknown, ...a: unknown[]) => unknown).apply(
    console[methodName],
    [console, ...args, badgeName],
  );

export const hostConfig = {
  rendererPackageName: RENDERER_PACKAGE,
  rendererVersion: RENDERER_VERSION,
  supportsMutation: true,
  supportsPersistence: false,
  supportsHydration: false,
  supportsMicrotasks: true,
  isPrimaryRenderer: true,
  warnsIfNotActing: false,
  noTimeout: NO_TIMEOUT,
  NotPendingTransition: null,
  HostTransitionContext: createContext(null),

  ...hostMutations,
  finalizeInitialChildren: () => false,
  shouldSetTextContent: () => false,
  getRootHostContext: () => ({}),
  getChildHostContext: (parent: object) => parent,
  getPublicInstance: (instance: OrionNode) => instance,
  prepareForCommit: () => null,
  resetAfterCommit() {},
  preparePortalMount() {},
  scheduleTimeout: (fn: () => void, ms?: number) => setTimeout(fn, ms),
  cancelTimeout: (id: number) => clearTimeout(id),
  scheduleMicrotask: (fn: () => void) => queueMicrotask(fn),

  setCurrentUpdatePriority,
  getCurrentUpdatePriority,
  resolveUpdatePriority,
  resolveEventType: () => null,
  resolveEventTimeStamp: () => NO_EVENT_TIMESTAMP,
  shouldAttemptEagerTransition: () => false,
  trackSchedulerEvent() {},
  requestPostPaintCallback() {},
  getInstanceFromNode: () => null,
  beforeActiveInstanceBlur() {},
  afterActiveInstanceBlur() {},
  prepareScopeUpdate() {},
  getInstanceFromScope: () => null,
  detachDeletedInstance() {},
  maySuspendCommit: () => false,
  maySuspendCommitOnUpdate: () => false,
  maySuspendCommitInSyncRender: () => false,
  preloadInstance: () => true,
  startSuspendingCommit() {},
  suspendInstance() {},
  waitForCommitToBeReady: () => null,
  getSuspendedCommitReason: () => null,
  resetFormInstance() {},
  bindToConsole,
  commitMount() {},
  resetTextContent() {},
};
