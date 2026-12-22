# @adoriona/orion-host

The UI side of the host bridge, with no framework: per-key state subscriptions, events delivered
in order and commands that return a Promise. The host delivers batches through
`__orionHostDeliver`; commands go out through `__orionHostCommand`, which the environment
installs (the native runtime or the preview's mocks). Types come from the `host.d.ts` that
`@adoriona/orion-vite` generates from the host schema. The `./mock` entry defines mocks and
connects them as the host in the browser, checking them against the schema.

## Public files

- `src/index.ts`: `getState`, `stateReader`, `subscribe`, `reuse`, `onEvent`, `command`, `deliver` and the types.
- `src/types.ts`: `HostState`, `HostEvents`, `HostCommands` (filled by `host.d.ts`) and helpers.
- `src/store.ts`, `src/events.ts`, `src/commands.ts`, `src/deliver.ts`: state, events, pending
  commands and batch delivery.
- `src/reuse.ts`: keeps the identity of the parts of a value that did not change.
- `src/bridge.ts`: the global names.
- `src/mock.ts`: `defineMock`, `connectMocks`, `schemaChecks`.
- `src/mock-host.ts`, `src/mock-types.ts`, `src/schema-check.ts`: the mock host, its types and
  the schema checks.
- `src/messages.ts`: error texts.

## Diagram

```mermaid
graph LR
  Host[host or mocks] -- "__orionHostDeliver(batch)" --> Deliver[deliver.ts]
  Deliver --> Store[store.ts] --> Subscribers
  Deliver --> Events[events.ts] --> Listeners
  Deliver --> Commands[commands.ts] --> Promises
  Commands -- "__orionHostCommand(id, name, args)" --> Host
  Mock[mock.ts] --> MockHost[mock-host.ts] --> Checks[schema-check.ts]
```
