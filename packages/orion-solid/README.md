# @adoriona/orion-solid

Solid renderer for Orion. It is a `solid-js/universal` renderer that builds the tree in
`@adoriona/orion-dom`: elements become Orion elements, `class` and other props become attributes,
and `onClick`, `onPointerEnter`, `onPointerLeave`, `onPointerDown` and `onPointerUp` become event
listeners. Solid's JSX compiler imports the renderer from this package when `vite-plugin-solid` is
set to `{ generate: "universal", moduleName: "@adoriona/orion-solid" }`. It also has host primitives
(`useHostState` returns a signal accessor, `useHostEvent`, `useHostCommand`) over
`@adoriona/orion-host`. How it compares with the other adapters:
[frameworks](../../apps/docs/architecture/frameworks.md).

## Public files

- `src/index.ts`: package entry; the renderer functions the compiled JSX imports, `render` and the
  host primitives.
- `src/renderer.ts`: the universal renderer over Orion nodes; `render` mounts on the UI root by
  default.
- `src/set-property.ts`: how one prop maps to attributes, listeners or a warning.
- `src/event-handlers.ts`: swaps an element's listener when the handler changes.
- `src/prop-names.ts`: the props the renderer knows.
- `src/host-primitives.ts`: `useHostState`, `useHostEvent`, `useHostCommand`.
- `src/messages.ts`: warning texts.

## Diagram

```mermaid
graph LR
  Jsx[JSX compiled by vite-plugin-solid] --> Index[index.ts]
  Index --> Renderer[renderer.ts]
  Renderer --> SetProperty[set-property.ts]
  SetProperty --> Handlers[event-handlers.ts]
  Renderer --> Dom["@adoriona/orion-dom"]
  Handlers --> Dom
  App[Solid components] --> Primitives[host-primitives.ts] --> Host["@adoriona/orion-host"]
```
