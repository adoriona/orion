import { document, type OrionElement } from "@adoriona/orion-dom";
import { ConcurrentRoot } from "react-reconciler/constants.js";
import { CAUGHT_ERROR, errorLabel, RECOVERABLE_ERROR, UNCAUGHT_ERROR } from "./messages.ts";
import { reconciler } from "./reconciler.ts";
import type { Root } from "./types.ts";

const NO_IDENTIFIER_PREFIX = "";

const report = (kind: string) => (error: unknown) => console.error(errorLabel(kind), error);

export function createRoot(container: OrionElement = document.root): Root {
  const root = (reconciler.createContainer as (...args: unknown[]) => unknown)(
    container,
    ConcurrentRoot,
    null,
    false,
    null,
    NO_IDENTIFIER_PREFIX,
    report(UNCAUGHT_ERROR),
    report(CAUGHT_ERROR),
    report(RECOVERABLE_ERROR),
    () => {},
  );
  return {
    render(children) {
      reconciler.updateContainer(children, root as never, null, null);
    },
    unmount() {
      reconciler.updateContainer(null, root as never, null, null);
    },
  };
}
