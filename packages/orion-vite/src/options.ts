export type PreviewMode = "wasm" | "dom";

export interface OrionOptions {
  /** The UI entry module, relative to the Vite root. */
  entry?: string;
  /** Font files bundled with the UI, relative to the Vite root. The first one is the default. */
  fonts?: string[];
  /** The host schema (JSON) the UI talks to, relative to the Vite root. */
  host?: string;
  /** Folder with `*.mock.ts` files that stand in for the host in the preview. */
  mocks?: string;
  /** Where the TypeScript types generated from the host schema go. */
  hostTypes?: string;
  /** How the preview draws: the core on a canvas (`wasm`) or browser DOM with resolved styles (`dom`). */
  preview?: PreviewMode;
  /** The CSS contract version the UI targets; properties added in later versions are lint errors. */
  contract?: number;
}

export const DEFAULT_ENTRY = "src/main.tsx";
export const DEFAULT_MOCKS = "mocks";
export const DEFAULT_HOST_TYPES = "src/host.d.ts";
export const DEFAULT_PREVIEW: PreviewMode = "wasm";
