# Puente con el host

El host (un juego, una aplicación, una herramienta) es dueño del estado; la UI lo lee y pide
acciones. El puente entre los dos sigue el [ADR 0006](../adr/0006-host-bridge-key-subscriptions)
y el [ADR 0009](../adr/0009-host-bridge-protocol).

## El esquema

El host describe lo que expone en un esquema JSON, agrupado en módulos:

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

| Tipo                  | Significado                           |
| --------------------- | ------------------------------------- |
| `"number"`            | Un número                             |
| `"string"`            | Un string                             |
| `"boolean"`           | `true` o `false`                      |
| `"T?"`                | `T` o `null`, por ejemplo `"string?"` |
| `[T]`                 | Una lista de `T`                      |
| `{ "clave": T, ... }` | Un objeto con exactamente esas claves |

Las claves se escriben `módulo.clave` en todas partes: `player.hp`, `player.levelUp`,
`player.rest`. El host de ejemplo de `apps/demo/host.schema.json` tiene cuatro módulos: `player`,
`clock`, `inventory` y `settings`.

## Del lado de la UI

`@adoriona/orion-host` es la API sin framework; `@adoriona/orion-react` la envuelve en hooks.

| API                          | Hook                     | Qué hace                                             |
| ---------------------------- | ------------------------ | ---------------------------------------------------- |
| `getState(key)`, `subscribe` | `useHostState(key)`      | Lee una clave del estado y re-renderiza si cambia    |
| `onEvent(name, listener)`    | `useHostEvent(name, fn)` | Llama a `fn` con cada evento, en orden               |
| `command(name, args)`        | `useHostCommand(name)`   | Envía un comando; devuelve una Promise del resultado |

```tsx
const hp = useHostState("player.hp") ?? 0;
const rest = useHostCommand("player.rest");
useHostEvent("player.levelUp", ({ level }) => notify(`Level ${level}`));
```

### Solo lo que cambió

Un valor que llega otra vez conserva la identidad de cada parte que sigue igual, y una clave cuyo
valor no cambió no avisa a nadie. `useHostState` acepta un selector para un componente que muestra
una parte de un valor más grande: solo vuelve a renderizar cuando cambia esa parte.

```tsx
const urgent = useHostState("quests.list", (list) => list?.filter((quest) => quest.urgent) ?? []);
```

El selector puede crear objetos nuevos, como aquí: lo que devuelve se compara con lo que devolvió
antes. Lee cada valor en el componente que lo muestra, no en lo alto de la pantalla, y un cambio
costará lo que cueste ese componente ([números](./benchmarks#un-frame-con-un-cambio)).
`reuse(previous, next)` hace la misma comparación con valores que llegan por otra vía, como los
resultados de los comandos.

## Tipos generados

`@adoriona/orion-vite` convierte el esquema en `src/host.d.ts` (opción `hostTypes`) al arrancar y
cada vez que el esquema cambia. El archivo amplía las interfaces de la API, así que TypeScript
revisa claves, payloads, argumentos y resultados. Se commitea con la UI; `dev.sh check` falla si
un build lo cambia, lo que significa que el esquema cambió y los tipos no se actualizaron.

## Del lado del host

En Rust, con `orion-js`:

```rust
runtime.set_host(HostSchema::from_json(SCHEMA)?)?;
runtime.set_state("player.hp", json!(42))?;
runtime.emit("player.levelUp", json!({ "level": 3 }))?;
for command in runtime.take_commands() {
    runtime.reply(command.id, handle(&command.name, &command.args))?;
}
```

Cada valor se valida contra el esquema. Un valor de estado con el tipo equivocado es un error para
el host; un comando que la UI envía con un nombre o argumentos inválidos recibe una respuesta de
error sin llegar al host. Poner una clave en el valor que ya tiene no envía nada.

## Un frame

```mermaid
sequenceDiagram
  participant H as Host
  participant R as orion-js
  participant U as UI (JS)
  H->>R: set_state / emit / reply
  Note over R: cambios, eventos y respuestas esperan
  H->>R: update(now)
  R->>U: un lote: cambios de estado, eventos, respuestas
  U->>U: los componentes suscritos re-renderizan
  U->>R: command(name, args)
  R-->>H: take_commands() en el siguiente paso
```

El lote se entrega al empezar `update`, antes de los timers y el render. Si nada cambió, el
puente no corre JS. Después de `load` se envía todo el estado una vez.

## Mocks en la vista previa

La [vista previa](./preview) no tiene host, así que cada UI lista mocks en su carpeta `mocks`:

```ts
import { defineMock } from "@adoriona/orion-host/mock";

export default defineMock("player", {
  state: { name: "Avery", hp: 120 },
  commands: { rest: (_args, host) => host.get("player.hp") ?? 0 },
  start: (host) => setInterval(() => host.set("player.hp", 100), 1000),
});
```

`state` debe dar todas las claves del módulo; los handlers de comandos reciben argumentos tipados
y un `host` con `get`, `set` y `emit`. La vista previa valida los mocks contra el esquema con las
mismas reglas que el host nativo. Los ejemplos reexportan los mocks del host de ejemplo desde
`apps/demo/mocks`, que replican la simulación en Rust de `apps/demo/src/sample_host`.

## UIs de la comunidad

Un host que deja a los jugadores instalar UIs hechas por otros ejecuta cada una como código no
confiable ([ADR 0007](../adr/0007-community-ui-permissions)).

El esquema dice qué puede hacer cada comando y qué versión de API ofrece el host:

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

Un comando sin `level` cuenta como `gameplay`. La UI declara lo que necesita en su configuración
de Vite, y el plugin lo escribe en `orion.json`:

```ts
orion({
  host: "host.schema.json",
  hostApi: "^1.0.0",
  permissions: ["state:read", "command:gameplay"],
});
```

| Permiso            | Permite                             | Por defecto en una UI de la comunidad |
| ------------------ | ----------------------------------- | ------------------------------------- |
| `state:read`       | recibir estado y eventos            | concedido                             |
| `command:ui`       | enviar comandos `level: "ui"`       | concedido                             |
| `command:gameplay` | enviar comandos `level: "gameplay"` | solo cuando el jugador acepta         |

En el lado del host:

```rust
let bundle = Bundle::read(dist)?;
bundle.check_host(&schema)?;                      // "^1.0.0" contra el "api" del esquema
let mut runtime = bundle.runtime(log)?;
runtime.set_limits(Limits::COMMUNITY);            // 64 MiB, 100 ms por llamada a la UI
runtime.set_permissions(Permissions::SILENT.intersect(bundle.permissions));
runtime.set_host(schema)?;
// más tarde, si el jugador acepta lo que pide bundle.permissions:
runtime.set_permissions(bundle.permissions);
```

Un comando sin su permiso recibe una respuesta de error y nunca llega al host. Sin `state:read`
la UI no recibe estado ni eventos. Una UI que se pasa de su tiempo o se queda sin memoria se
detiene: esa llamada y todas las siguientes devuelven `Error::Limit`, y el host descarta el
runtime y muestra su propia pantalla. La versión de la API del host sigue semver: `^1.2.0` acepta
cualquier 1.x desde la 1.2.0, y en las versiones 0.x también tiene que coincidir el minor.
