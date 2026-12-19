export interface StartOptions {
  canvas: HTMLCanvasElement;
  /** Element that shows build and runtime errors (CSS lint, bad DOM ops). */
  errors?: HTMLElement | null;
  /** Font URLs; the first one is the default family. */
  fonts?: string[];
}
