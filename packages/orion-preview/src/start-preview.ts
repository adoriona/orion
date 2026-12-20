import { type AnyMock, connectMocks } from "@adoriona/orion-host/mock";
import { errorBoard } from "./error-overlay.ts";
import { start } from "./start.ts";
import { startDom } from "./start-dom.ts";
import type { PreviewMode, StartPreviewOptions } from "./start-options.ts";

type Starter = (options: StartPreviewOptions) => Promise<unknown>;

const STARTERS: Record<PreviewMode, Starter> = {
  wasm: ({ canvas, errors, fonts }) => start({ canvas, errors, fonts }),
  dom: ({ root, errors, fonts }) => startDom({ root, errors, fonts }),
};

const errorText = (error: unknown): string => (error instanceof Error ? error.message : `${error}`);

export async function startPreview(options: StartPreviewOptions): Promise<void> {
  const mode: PreviewMode = options.mode === "dom" ? "dom" : "wasm";
  (mode === "dom" ? options.root : options.canvas).hidden = false;
  await STARTERS[mode](options);
  try {
    if (options.host) connectMocks(options.host.schema, options.host.mocks as AnyMock[]);
    await options.load();
  } catch (error) {
    errorBoard(options.errors).show("load", errorText(error));
  }
}
