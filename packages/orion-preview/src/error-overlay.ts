import { bridgeGlobals, CSS_ERRORS_GLOBAL } from "./bridge.ts";
import { cssLintFailed } from "./messages.ts";

export type ShowError = (message: string | null) => void;

export type ErrorSource = "build" | "css" | "runtime" | "load";

export interface ErrorBoard {
  show(source: ErrorSource, message: string | null): void;
}

const VITE_ERROR = "vite:error";
const VITE_AFTER_UPDATE = "vite:afterUpdate";
const SOURCE_SEPARATOR = "\n\n";

const boards = new WeakMap<HTMLElement, ErrorBoard>();
const detached: ErrorBoard = { show: () => {} };

export function errorBoard(errors: HTMLElement | null | undefined): ErrorBoard {
  if (!errors) return detached;
  const existing = boards.get(errors);
  if (existing) return existing;
  const messages = new Map<ErrorSource, string>();
  const board: ErrorBoard = {
    show(source, message) {
      if (message === null) messages.delete(source);
      else messages.set(source, message);
      errors.textContent = [...messages.values()].join(SOURCE_SEPARATOR);
      errors.hidden = messages.size === 0;
      if (message) console.error(message);
    },
  };
  boards.set(errors, board);
  return board;
}

export function errorOverlay(errors: HTMLElement | null | undefined): ShowError {
  const board = errorBoard(errors);
  return (message) => board.show("runtime", message);
}

export function showBuildErrors(errors: HTMLElement | null | undefined): void {
  const board = errorBoard(errors);
  const cssFiles = new Map<string, string>();
  bridgeGlobals[CSS_ERRORS_GLOBAL] = (file, text) => {
    if (text === null) cssFiles.delete(file);
    else cssFiles.set(file, text);
    board.show("css", cssFiles.size > 0 ? cssLintFailed([...cssFiles.values()].join("\n")) : null);
  };
  if (!import.meta.hot) return;
  import.meta.hot.on(VITE_ERROR, (payload: { err: { message: string } }) =>
    board.show("build", payload.err.message),
  );
  import.meta.hot.on(VITE_AFTER_UPDATE, () => board.show("build", null));
}
