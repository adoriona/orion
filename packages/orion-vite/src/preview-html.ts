import type { PreviewMode } from "./options.ts";

const PREVIEW_MODULE = "@adoriona/orion-preview";
const HOST_MODULE = "virtual:orion-host";
const CANVAS_ID = "orion-canvas";
const ROOT_ID = "orion-root";
const ERRORS_ID = "orion-errors";

/** As `@adoriona/orion-preview` takes it. */
export interface PreviewFont {
  url: string;
  family: string;
  weight: number;
}

export interface PreviewPage {
  entry: string;
  fonts: PreviewFont[];
  host: boolean;
  mode: PreviewMode;
}

const hostImport = (host: boolean): string =>
  host ? `const host = await import("${HOST_MODULE}");` : "const host = undefined;";

export function previewHtml({ entry, fonts, host, mode }: PreviewPage): string {
  return `<!doctype html>
<html lang="en">
  <head>
    <meta charset="UTF-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
    <title>Orion preview</title>
    <style>
      html, body { margin: 0; height: 100%; overflow: hidden; background: #000; }
      #${CANVAS_ID}, #${ROOT_ID} { display: block; width: 100vw; height: 100vh; touch-action: none; }
      #${ROOT_ID} { position: relative; overflow: hidden; }
      [hidden] { display: none !important; }
      #${ERRORS_ID} { position: fixed; left: 0; right: 0; bottom: 0; margin: 0; padding: 12px 16px;
        max-height: 40vh; overflow: auto; font: 13px/1.5 ui-monospace, monospace; color: #ffd7d7;
        background: rgba(60, 0, 0, 0.92); white-space: pre-wrap; z-index: 1; }
    </style>
  </head>
  <body>
    <canvas id="${CANVAS_ID}" hidden></canvas>
    <div id="${ROOT_ID}" hidden></div>
    <pre id="${ERRORS_ID}" hidden></pre>
    <script type="module">
      import { startPreview } from "${PREVIEW_MODULE}";
      ${hostImport(host)}
      await startPreview({
        mode: new URLSearchParams(location.search).get("mode") ?? ${JSON.stringify(mode)},
        canvas: document.getElementById("${CANVAS_ID}"),
        root: document.getElementById("${ROOT_ID}"),
        errors: document.getElementById("${ERRORS_ID}"),
        fonts: ${JSON.stringify(fonts)},
        host,
        load: () => import(${JSON.stringify("/" + entry)}),
      });
    </script>
  </body>
</html>
`;
}
