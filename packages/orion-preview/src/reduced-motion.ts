import type { OrionPreview } from "../wasm/orion_wasm.js";

const REDUCED_MOTION_QUERY = "(prefers-reduced-motion: reduce)";

export function followReducedMotion(preview: OrionPreview): void {
  const query = window.matchMedia(REDUCED_MOTION_QUERY);
  preview.set_reduced_motion(query.matches);
  query.addEventListener("change", (e) => preview.set_reduced_motion(e.matches));
}
