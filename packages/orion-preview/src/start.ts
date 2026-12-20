import init, { OrionPreview } from "../wasm/orion_wasm.js";
import { PREVIEW_GLOBAL } from "./bridge.ts";
import { fitCanvas, pixelRatio, trackCanvasSize } from "./canvas-size.ts";
import { errorOverlay, showBuildErrors } from "./error-overlay.ts";
import { loadFonts } from "./fonts.ts";
import { startFrameLoop } from "./frame-loop.ts";
import { previewRunning } from "./messages.ts";
import { forwardKeyInput } from "./key-input.ts";
import { forwardPointerInput } from "./pointer-input.ts";
import { followReducedMotion } from "./reduced-motion.ts";
import type { StartOptions } from "./start-options.ts";

export async function start({ canvas, errors, fonts = [] }: StartOptions): Promise<OrionPreview> {
  await init();
  fitCanvas(canvas);
  const preview = await OrionPreview.create(canvas);
  await loadFonts(preview, fonts);
  preview.resize(canvas.width, canvas.height, pixelRatio());
  trackCanvasSize(canvas, preview);

  const showError = errorOverlay(errors);
  forwardPointerInput(canvas, preview);
  forwardKeyInput(window, preview);
  followReducedMotion(preview);
  startFrameLoop(preview, showError);
  showBuildErrors(errors);

  // oxlint-disable-next-line no-console -- startup notice, kept at info level
  console.info(previewRunning(preview.backend()));
  window[PREVIEW_GLOBAL] = preview;
  return preview;
}
