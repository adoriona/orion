# @adoriona/orion-preact

Preact renderer for Orion. Preact needs no renderer layer: it diffs straight onto
`@adoriona/orion-dom`, creating nodes from the container's `ownerDocument` (the Orion document),
setting `class` and other props as attributes and `on*` props as listeners. This package mounts
on the UI root and adds hooks for the host bridge (`useHostState`, `useHostEvent`,
`useHostCommand`, from `preact/hooks`) over `@adoriona/orion-host`. Use `class`, not `className`.
How it compares with the other adapters: [frameworks](../../apps/docs/architecture/frameworks.md).

## Public files

- `src/index.ts`: package entry; exports `render` and the host hooks.
- `src/render.ts`: `render`, mounts a Preact tree on an Orion element (the UI root by default).
- `src/host-hooks.ts`: `useHostState`, `useHostEvent`, `useHostCommand`.

## Diagram

```mermaid
graph LR
  App[Preact components] --> Render[render.ts]
  Render --> Preact[preact]
  Preact -- "ownerDocument, insertBefore, setAttribute, addEventListener" --> Dom["@adoriona/orion-dom"]
  App --> HostHooks[host-hooks.ts] --> Host["@adoriona/orion-host"]
```
