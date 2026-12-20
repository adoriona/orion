# @adoriona/orion-vue

Vue renderer for Orion. It is a Vue 3 custom renderer (`createRenderer` from `@vue/runtime-core`)
that builds the tree in `@adoriona/orion-dom`: elements become Orion elements, `class` and other
props become attributes, and `onClick`, `onPointerdown` and `onPointerup` become event listeners
whose errors go through Vue's error handling. It re-exports the Vue runtime, so the Orion Vite
plugin points `vue` imports (including the ones compiled from single-file components) at this
package. It also has composables for the host bridge (`useHostState`, `useHostEvent`,
`useHostCommand`) over `@adoriona/orion-host`. How it compares with the other adapters:
[frameworks](../../apps/docs/architecture/frameworks.md).

## Public files

- `src/index.ts`: package entry; re-exports `@vue/runtime-core` and adds `createApp`, `render`,
  the `OrionApp` type and the host composables.
- `src/renderer.ts`: the renderer; `createApp(...).mount()` mounts on the UI root by default.
- `src/node-ops.ts`: tree operations over Orion nodes (comments become empty text nodes, which
  stay out of the core).
- `src/patch-prop.ts`: how one prop maps to attributes, listeners or a warning.
- `src/event-handlers.ts`: one listener per element and event; the handler is swapped in place.
- `src/prop-names.ts`: the props the renderer knows.
- `src/host-composables.ts`: `useHostState` (a shallow ref), `useHostEvent`, `useHostCommand`.
- `src/messages.ts`: warning texts.

## Diagram

```mermaid
graph LR
  App[Vue components] --> Renderer[renderer.ts]
  Renderer --> NodeOps[node-ops.ts]
  Renderer --> PatchProp[patch-prop.ts]
  PatchProp --> Handlers[event-handlers.ts]
  NodeOps --> Dom["@adoriona/orion-dom"]
  Handlers --> Dom
  App --> Composables[host-composables.ts] --> Host["@adoriona/orion-host"]
```
