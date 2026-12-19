# 0005. WASM preview on a canvas

- **Status:** Accepted
- **Date:** 2026-12-16

## Context

Authors want to see changes instantly. Rendering the UI as plain HTML in the browser would be fast
to build, but layout, text and CSS support would differ from what the host draws, and the
differences would show up late.

## Decision

The preview is the Orion core compiled to WASM (`orion-wasm`), drawing with the same wgpu renderer
on a `<canvas>`. It uses WebGPU and falls back to WebGL2. Components run in the browser's JS and
reach the core through the same minimal DOM. A DOM-based mode with mocked host data may exist for
debugging, but the canvas is the reference.

## Consequences

- The preview shows the same pixels as the native viewer, including CSS errors.
- Hot reload of CSS replaces style tables without rebuilding the node tree, so state survives.
- The preview needs a WASM build of the core (`dev.sh build`) and a matching `wasm-bindgen-cli`.
- The renderer code must stay within what WebGL2 can do.
