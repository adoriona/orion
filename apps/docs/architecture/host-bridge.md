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

### Only what changed

A value that arrives again keeps the identity of every part that is still equal, and a key whose
value did not change notifies nobody. `useHostState` takes a selector for a component that shows a
part of a larger value: it renders again only when that part changes.

```tsx
const urgent = useHostState("quests.list", (list) => list?.filter((quest) => quest.urgent) ?? []);
```

The selector may build new objects, as here: what it returns is compared with what it returned
before. Read a value in the component that shows it, not at the top of the screen, and a change
costs what that component costs ([numbers](./benchmarks#a-changed-frame)). `reuse(previous, next)`
does the same comparison for values that come some other way, such as command results.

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

## Community UIs

A host that lets players install UIs made by others runs each one as untrusted code
([ADR 0007](../adr/0007-community-ui-permissions)).

The schema says what each command may do and which API version the host offers:

```json
{
  "version": 0,
  "api": "1.0.0",
  "modules": {
    "shop": {
      "state": { "coins": "number" },
      "commands": {
        "buy": { "args": { "id": "number" }, "result": "number", "level": "gameplay" },
        "sort": { "args": {}, "result": "boolean", "level": "ui" }
      }
    }
  }
}
```

A command without `level` counts as `gameplay`. The UI declares what it needs in its Vite config,
and the plugin writes it to `orion.json`:

```ts
orion({
  host: "host.schema.json",
  hostApi: "^1.0.0",
  permissions: ["state:read", "command:gameplay"],
});
```

| Permission         | Allows                            | Default for a community UI    |
| ------------------ | --------------------------------- | ----------------------------- |
| `state:read`       | receive state and events          | granted                       |
| `command:ui`       | send `level: "ui"` commands       | granted                       |
| `command:gameplay` | send `level: "gameplay"` commands | only after the player accepts |

On the host side:

```rust
let bundle = Bundle::read(dist)?;
bundle.check_host(&schema)?;                      // "^1.0.0" against the schema's "api"
let mut runtime = bundle.runtime(log)?;
runtime.set_limits(Limits::COMMUNITY);            // 64 MiB, 100 ms per call into the UI
runtime.set_permissions(Permissions::SILENT.intersect(bundle.permissions));
runtime.set_host(schema)?;
// later, if the player accepts what bundle.permissions asks for:
runtime.set_permissions(bundle.permissions);
```

A command without its permission gets an error reply and never reaches the host. Without
`state:read` the UI receives no state or events. A UI that runs past its time limit or out of
memory is stopped: that call and every later one return `Error::Limit`, and the host drops the
runtime and shows its own screen. The host API version follows semver: `^1.2.0` accepts any 1.x
from 1.2.0 on, and for 0.x versions the minor must match too.
