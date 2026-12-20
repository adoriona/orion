// oxlint-disable-next-line import/no-unassigned-import -- installs the bridge globals the frame loop reads
import "@adoriona/orion-dom";

export type {
  PreviewHost,
  PreviewMode,
  StartDomOptions,
  StartOptions,
  StartPreviewOptions,
} from "./start-options.ts";
export { start } from "./start.ts";
export { startDom } from "./start-dom.ts";
export { startPreview } from "./start-preview.ts";
