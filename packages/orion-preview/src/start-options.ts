export interface StartOptions {
  canvas: HTMLCanvasElement;
  /** Element that shows build and runtime errors (CSS lint, bad DOM ops). */
  errors?: HTMLElement | null;
  /** Font URLs; the first one is the default family. */
  fonts?: string[];
}

export interface StartDomOptions {
  root: HTMLElement;
  errors?: HTMLElement | null;
  fonts?: string[];
}

export type PreviewMode = "wasm" | "dom";

export interface PreviewHost {
  schema: unknown;
  mocks: unknown[];
}

export interface StartPreviewOptions {
  mode: string;
  canvas: HTMLCanvasElement;
  root: HTMLElement;
  errors?: HTMLElement | null;
  fonts?: string[];
  host?: PreviewHost;
  load: () => Promise<unknown>;
}
