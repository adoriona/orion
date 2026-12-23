# @adoriona/orion-react

React renderer for Orion. It is a react-reconciler 0.34 host config (React 19) that builds the tree
in `@adoriona/orion-dom`: host components become Orion elements, `className` and other props become
attributes, and `onClick`, `onPointerEnter`, `onPointerLeave`, `onPointerDown` and `onPointerUp`
become event listeners that run at React's discrete priority. It also has hooks for the host bridge
(`useHostState`, `useHostEvent`, `useHostCommand`) over `@adoriona/orion-host`. How it compares with
the other adapters: [frameworks](../../apps/docs/architecture/frameworks.md).

## Public files

- `src/index.ts`: package entry; exports `createRoot`, the `Root` type and the host hooks.
- `src/root.ts`: `createRoot`, mounts a React tree on an Orion element (the UI root by default).
- `src/types.ts`: `Root` and the prop and handler types.
- `src/host-config.ts`: the host config handed to react-reconciler.
- `src/host-mutations.ts`: instance creation, tree mutations and prop updates.
- `src/set-prop.ts`: how one prop maps to attributes, listeners or a warning.
- `src/prop-names.ts`: the props and attribute names the renderer knows.
- `src/host-hooks.ts`: `useHostState`, `useHostEvent`, `useHostCommand`.
- `src/messages.ts`: warning and error texts.

## Diagram

```mermaid
graph LR
  App[React app] --> Root[root.ts]
  Root --> Reconciler[reconciler.ts]
  Reconciler --> Config[host-config.ts]
  Config --> Mutations[host-mutations.ts]
  Config --> Priority[update-priority.ts]
  Mutations --> SetProp[set-prop.ts]
  SetProp --> Handlers[event-handlers.ts]
  Mutations --> Dom["@adoriona/orion-dom"]
  Handlers --> Dom
  App --> HostHooks[host-hooks.ts] --> Host["@adoriona/orion-host"]
```
