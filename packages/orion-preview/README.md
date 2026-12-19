# @adoriona/orion-preview

Browser preview for Orion. It loads the core compiled to WASM (generated into `wasm/`), draws on a
canvas with wgpu, forwards pointer input to the DOM listeners and applies the DOM op batch every
frame. Build and runtime errors show in an overlay element. It depends on `@adoriona/orion-dom` and
is started by the page the Vite plugin serves.

## Public files

- `src/index.ts`: package entry; loads `@adoriona/orion-dom` and exports `start`.
- `src/start.ts`: `start`, boots the core on a canvas and sets `window.__orionPreview`.
- `src/start-options.ts`: `StartOptions` (`canvas`, `errors`, `fonts`).
- `src/bridge.ts`: names of the globals shared with orion-dom and the tests.
- `src/messages.ts`: error and log texts.

## Diagram

```mermaid
graph LR
  Page[preview page] --> Start[start.ts]
  Start --> Wasm[wasm core]
  Start --> Canvas[canvas-size.ts]
  Start --> Fonts[fonts.ts]
  Start --> Pointer[pointer-input.ts]
  Start --> Loop[frame-loop.ts]
  Start --> Overlay[error-overlay.ts]
  Pointer -- __orionDispatch --> Dom["@adoriona/orion-dom"]
  Loop -- __orionTakeOps --> Dom
  Loop --> Wasm
```
