# @adoriona/orion-preview

Browser preview for Orion, in two modes. `wasm` mode (`start`) loads the core compiled to WASM
(generated into `wasm/`), draws on a canvas with wgpu, forwards pointer input to the DOM listeners
and applies the DOM op batch every frame. `dom` mode (`startDom`) mirrors the same ops into real
browser DOM: every element gets its declarations resolved from Orion's style tables as an inline
style on top of a reset (`all: unset`), so no stylesheet cascade applies. It validates ops and
tables like the core and fails with the same messages, but layout and text come from the browser,
so it is not pixel-perfect; it is also the mode for debugging with the browser DevTools. In both
modes build and runtime errors show in an overlay element. It depends on `@adoriona/orion-dom` and
is started by the page the Vite plugin serves through `startPreview`, which picks the mode,
connects the host mocks (`@adoriona/orion-host/mock`) and loads the UI. Stylesheets with lint
errors report them to the panel and keep their valid rules.

## Public files

- `src/index.ts`: package entry; loads `@adoriona/orion-dom` and exports `startPreview`, `start`
  and `startDom`.
- `src/start-preview.ts`: `startPreview`, mode choice, host mocks and UI loading.
- `src/start.ts`: `start`, boots the core on a canvas and sets `window.__orionPreview`.
- `src/start-dom.ts`: `startDom`, boots `dom` mode on a root element and sets
  `window.__orionPreview`.
- `src/start-options.ts`: `StartOptions` (`canvas`, `errors`, `fonts`), `StartDomOptions`
  (`root`, `errors`, `fonts`) and `StartPreviewOptions`.
- `src/error-overlay.ts`: the error panel, one message per source (build, CSS, runtime, load).
- `src/preview-probes.ts`: `PreviewProbes`, the probe methods tests call on `window.__orionPreview`
  in both modes (`backend`, `node_count`, `text_by_class`, `box_by_class`,
  `pointer_over`).
- `src/frame-loop.ts`: per-frame op intake shared by both modes (`FrameTarget`).
- `src/bridge.ts`: names of the globals shared with orion-dom and the tests.
- `src/messages.ts`: error and log texts, including the core's op and style table errors.
- `src/dom/`: `dom` mode, one responsibility per file:
  - `dom-preview.ts`: `DomPreview`, ties the mirror, the style sheets and restyling together and
    answers the probes.
  - `op-handlers.ts`, `op-args.ts`: op batch parsing and routing with the core's argument checks.
  - `mirror-tree.ts`: id to DOM node map that applies the tree ops.
  - `style-table.ts`, `compound.ts`, `core-value.ts`, `json-fields.ts`: style table validation into
    rules with a CSS selector string, a specificity and parsed declarations.
  - `selector-text.ts`: compiled compounds back to a CSS selector (`root` maps to the root element).
  - `rule-order.ts`: matching rules ordered by specificity, then sheet order.
  - `properties.ts`, `keywords.ts`, `css-value.ts`, `inline-style.ts`: table values to inline CSS
    the way the core applies them.
  - `keyframes.ts`: the `@keyframes` of the tables as CSS text.
  - `restyle.ts`: writes the inline style of every element.
  - `pointer-input.ts`: forwards pointer events and marks hover/active changes.
  - `fonts.ts`: loads the fonts, and the family list that keeps to them.

## Diagram

```mermaid
graph LR
  Page[preview page] --> Preview[start-preview.ts]
  Preview --> Start[start.ts]
  Preview --> StartDom[start-dom.ts]
  Preview --> Mocks["@adoriona/orion-host/mock"]
  Start --> Wasm[wasm core]
  Start --> Canvas[canvas-size.ts]
  Start --> Fonts[fonts.ts]
  Start --> Pointer[pointer-input.ts]
  Start --> Loop[frame-loop.ts]
  Start --> Overlay[error-overlay.ts]
  StartDom --> DomPreview[dom/dom-preview.ts]
  StartDom --> DomFonts[dom/fonts.ts]
  StartDom --> DomPointer[dom/pointer-input.ts]
  StartDom --> Loop
  StartDom --> Overlay
  DomPreview --> Ops[dom/op-handlers.ts]
  Ops --> Mirror[dom/mirror-tree.ts]
  Ops --> Table[dom/style-table.ts]
  DomPreview --> Restyle[dom/restyle.ts]
  Restyle --> Inline[dom/inline-style.ts]
  Pointer -- __orionDispatch --> Dom["@adoriona/orion-dom"]
  DomPointer -- __orionDispatch --> Dom
  Loop -- __orionTakeOps --> Dom
  Loop --> Wasm
  Loop --> DomPreview
```
