# Host bridge

The host (a game, an app, a tool) owns the state; the UI reads it and asks for actions. The bridge
between them follows [ADR 0006](../adr/0006-host-bridge-key-subscriptions) and
[ADR 0009](../adr/0009-host-bridge-protocol).

## The schema

The host describes what it exposes in a JSON schema, grouped in modules:

```json
{
  "version": 0,
  "modules": {
    "player": {
      "state": { "name": "string", "hp": "number" },
      "events": { "levelUp": { "level": "number" } },
      "commands": { "rest": { "args": {}, "result": "number" } }
    }
  }
}
```

| Type                | Meaning                           |
| ------------------- | --------------------------------- |
| `"number"`          | A number                          |
| `"string"`          | A string                          |
| `"boolean"`         | `true` or `false`                 |
| `"T?"`              | `T` or `null`, e.g. `"string?"`   |
| `[T]`               | A list of `T`                     |
| `{ "key": T, ... }` | An object with exactly these keys |

Keys are written `module.key` everywhere: `player.hp`, `player.levelUp`, `player.rest`. The sample
host in `apps/demo/host.schema.json` has four modules: `player`, `clock`, `inventory` and
`settings`.

## The UI side

`@adoriona/orion-host` is the framework-free API; `@adoriona/orion-react` wraps it in hooks.

| API                          | Hook                     | What it does                                     |
| ---------------------------- | ------------------------ | ------------------------------------------------ |
| `getState(key)`, `subscribe` | `useHostState(key)`      | Reads a state key and re-renders when it changes |
| `onEvent(name, listener)`    | `useHostEvent(name, fn)` | Calls `fn` for each event, in order              |
| `command(name, args)`        | `useHostCommand(name)`   | Sends a command; returns a Promise of the result |

```tsx
const hp = useHostState("player.hp") ?? 0;
const rest = useHostCommand("player.rest");
useHostEvent("player.levelUp", ({ level }) => notify(`Level ${level}`));
```

## Generated types

`@adoriona/orion-vite` turns the schema into `src/host.d.ts` (the `hostTypes` option) on every
start and whenever the schema changes. The file augments the API's interfaces, so keys, payloads,
arguments and results are checked by TypeScript. It is committed with the UI; `dev.sh check`
fails if a build changes it, which means the schema moved and the types were not updated.

## The host side

In Rust, through `orion-js`:

```rust
runtime.set_host(HostSchema::from_json(SCHEMA)?)?;
runtime.set_state("player.hp", json!(42))?;
runtime.emit("player.levelUp", json!({ "level": 3 }))?;
for command in runtime.take_commands() {
    runtime.reply(command.id, handle(&command.name, &command.args))?;
}
```

Every value is checked against the schema. A state value of the wrong type is an error for the
host; a command the UI sends with a bad name or bad arguments gets an error reply without
reaching the host. Setting a key to the value it already has sends nothing.

## One frame

```mermaid
sequenceDiagram
  participant H as Host
  participant R as orion-js
  participant U as UI (JS)
  H->>R: set_state / emit / reply
  Note over R: changes, events and replies wait
  H->>R: update(now)
  R->>U: one batch: state changes, events, replies
  U->>U: subscribed components re-render
  U->>R: command(name, args)
  R-->>H: take_commands() on the next step
```

The batch is delivered at the start of `update`, before timers and rendering. When nothing
changed, no JS runs for the bridge. After `load`, the whole state is sent once.

## Mocks in the preview

The [live preview](./preview) has no host, so each UI lists mocks in its `mocks` folder:

```ts
import { defineMock } from "@adoriona/orion-host/mock";

export default defineMock("player", {
  state: { name: "Avery", hp: 120 },
  commands: { rest: (_args, host) => host.get("player.hp") ?? 0 },
  start: (host) => setInterval(() => host.set("player.hp", 100), 1000),
});
```

`state` must give every key of the module; command handlers get typed arguments and a `host` with
`get`, `set` and `emit`. The preview checks mocks against the schema with the same rules as the
native host. The examples re-export the sample host's mocks from `apps/demo/mocks`, which mirror
the Rust simulation in `apps/demo/src/sample_host`.
