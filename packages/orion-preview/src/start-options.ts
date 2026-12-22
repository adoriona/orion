export interface PreviewFont {
  url: string;
  family: string;
  weight: number;
}

export interface StartOptions {
  canvas: HTMLCanvasElement;
  /** Element that shows build and runtime errors (CSS lint, bad DOM ops). */
  errors?: HTMLElement | null;
  /** The first family is the default one; the others are its fallbacks. */
  fonts?: PreviewFont[];
}

export interface StartDomOptions {
  root: HTMLElement;
  errors?: HTMLElement | null;
  fonts?: PreviewFont[];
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
  fonts?: PreviewFont[];
  host?: PreviewHost;
  load: () => Promise<unknown>;
}
