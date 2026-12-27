import type { FontOptions } from "./fonts.ts";

export type PreviewMode = "wasm" | "dom";

export const PERMISSIONS = ["state:read", "command:ui", "command:gameplay"] as const;
export type Permission = (typeof PERMISSIONS)[number];

/** Changes the source of a sheet before it is compiled. `query` is the one of the import, `?table&…`. */
export type RewriteCss = (source: string, file: string, query: URLSearchParams) => string;

export interface OrionOptions {
  /** The UI entry module, relative to the Vite root. */
  entry?: string;
  /**
   * Font files bundled with the UI, relative to the Vite root. The first family is the default and
   * the others are its fallbacks. An object names what CSS calls a file; a plain path takes the
   * family and the weight written in the file.
   */
  fonts?: (string | FontOptions)[];
  /** The host schema (JSON) the UI talks to, relative to the Vite root. */
  host?: string;
  /** Folder with `*.mock.ts` files that stand in for the host in the preview. */
  mocks?: string;
  /** Where the TypeScript types generated from the host schema go. */
  hostTypes?: string;
  /** How the preview draws: the core on a canvas (`wasm`) or browser DOM with resolved styles (`dom`). */
  preview?: PreviewMode;
  /** What a sheet says in the end: the place for the UI's own names for colours, sizes or fonts. */
  rewriteCss?: RewriteCss;
  /** The CSS contract version the UI targets; properties added in later versions are lint errors. */
  contract?: number;
  /** What a community UI asks the host for; the host grants all or part of it. */
  permissions?: Permission[];
  /** The host API range the UI is built against, like `^1.2.0`; the host checks it on load. */
  hostApi?: string;
}

export const DEFAULT_ENTRY = "src/main.tsx";
export const DEFAULT_MOCKS = "mocks";
export const DEFAULT_HOST_TYPES = "src/host.d.ts";
export const DEFAULT_PREVIEW: PreviewMode = "wasm";
