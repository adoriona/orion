import { PREVIEW_GLOBAL } from "./bridge.ts";
import { DomPreview } from "./dom/dom-preview.ts";
import { loadDomFonts } from "./dom/fonts.ts";
import { forwardDomPointerInput } from "./dom/pointer-input.ts";
import { errorOverlay, showBuildErrors } from "./error-overlay.ts";
import { startFrameLoop } from "./frame-loop.ts";
import { previewRunning } from "./messages.ts";
import type { StartDomOptions } from "./start-options.ts";

export async function startDom({ root, errors, fonts = [] }: StartDomOptions): Promise<DomPreview> {
  const preview = new DomPreview(root, await loadDomFonts(fonts));
  const showError = errorOverlay(errors);
  forwardDomPointerInput(root, preview);
  startFrameLoop(preview, showError);
  showBuildErrors(errors);

  // oxlint-disable-next-line no-console -- startup notice, kept at info level
  console.info(previewRunning(preview.backend()));
  window[PREVIEW_GLOBAL] = preview;
  return preview;
}
