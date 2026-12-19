const PREVIEW_MODULE = "@adoriona/orion-preview";
const CANVAS_ID = "orion-canvas";
const ERRORS_ID = "orion-errors";

export function previewHtml(entry: string, fonts: string[]): string {
  return `<!doctype html>
<html lang="en">
  <head>
    <meta charset="UTF-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
    <title>Orion preview</title>
    <style>
      html, body { margin: 0; height: 100%; overflow: hidden; background: #000; }
      #${CANVAS_ID} { display: block; width: 100vw; height: 100vh; touch-action: none; }
      #${ERRORS_ID} { position: fixed; left: 0; right: 0; bottom: 0; margin: 0; padding: 12px 16px;
        max-height: 40vh; overflow: auto; font: 13px/1.5 ui-monospace, monospace; color: #ffd7d7;
        background: rgba(60, 0, 0, 0.92); white-space: pre-wrap; }
      #${ERRORS_ID}[hidden] { display: none; }
    </style>
  </head>
  <body>
    <canvas id="${CANVAS_ID}"></canvas>
    <pre id="${ERRORS_ID}" hidden></pre>
    <script type="module">
      import { start } from "${PREVIEW_MODULE}";
      await start({
        canvas: document.getElementById("${CANVAS_ID}"),
        errors: document.getElementById("${ERRORS_ID}"),
        fonts: ${JSON.stringify(fonts)},
      });
      await import(${JSON.stringify("/" + entry)});
    </script>
  </body>
</html>
`;
}
