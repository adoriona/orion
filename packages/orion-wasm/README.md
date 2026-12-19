# orion-wasm

The preview build: `orion-core` and `orion-wgpu` compiled to WebAssembly, drawing on a `<canvas>`
with WebGPU or WebGL2. `packages/tooling/build-wasm.mjs` builds it into
`packages/orion-preview/wasm`.

## Public files

- `src/lib.rs`: `OrionPreview`, the object the browser side creates (fonts, resize, ops, pointer
  input, frames and probes used by tests)

## Diagram

```mermaid
graph LR
  Preview[orion-preview] -->|ops, pointer| OrionPreview
  OrionPreview --> Ui[orion-core Ui]
  OrionPreview --> Renderer[orion-wgpu Renderer] --> Canvas[canvas]
```
