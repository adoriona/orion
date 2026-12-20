# Vista previa

La vista previa permite editar una UI en el navegador y verla tal como la va a dibujar el host.
No es el navegador renderizando HTML: es el núcleo de Orion compilado a WASM, dibujando con wgpu
sobre un `<canvas>` (ver [ADR 0005](../adr/0005-wasm-preview-on-canvas)).

Para abrirla con un ejemplo:

```sh
packages/tooling/dev.sh preview            # el contador
packages/tooling/dev.sh preview inventory  # o hud, settings
```

## Dos modos

| Modo   | Cómo dibuja                                                                  | Para qué sirve                                       |
| ------ | ---------------------------------------------------------------------------- | ---------------------------------------------------- |
| `wasm` | El núcleo compilado a WASM sobre un canvas (por defecto)                     | Ver los píxeles tal como los dibuja el host          |
| `dom`  | Elementos reales del navegador con los estilos del núcleo resueltos en línea | Inspeccionar el árbol con las DevTools del navegador |

La opción `preview` del plugin elige el modo por defecto; `?mode=dom` o `?mode=wasm` en la URL lo
cambia. Los dos modos leen las mismas tablas de estilo, aplican las mismas ops del DOM con los
mismos errores y exponen las mismas sondas en `window.__orionPreview` (`backend()`,
`node_count()`, `text_by_class()`, `box_by_class()`).

## Host simulado

Cuando el plugin tiene un esquema `host`, la página carga los archivos `*.mock.ts` de la carpeta
`mocks` antes de la UI y los conecta como host. Los mocks se validan contra el esquema igual que el
host nativo valida el real, así que una clave o un tipo equivocado falla igual en los dos. Ver
[puente con el host](./host-bridge).

## Cómo encaja todo

```mermaid
flowchart LR
  subgraph node["Servidor de Vite"]
    plugin["@adoriona/orion-vite"]
    css["style.css"] --> plugin
    tsx["componentes"] --> react["plugin de React<br/>Fast Refresh"]
  end
  subgraph page["Página del navegador"]
    comp["componentes + orion-react + orion-dom<br/>(JS del navegador)"]
    prev["@adoriona/orion-preview"]
    wasm["orion-wasm<br/>núcleo + renderer wgpu"]
    canvas["canvas"]
    panel["panel de errores"]
    comp -- "takeOps()" --> prev --> wasm --> canvas
    prev --> panel
  end
  plugin -- "página, fuentes, tablas de estilo" --> page
  react --> comp
```

- **La página.** El plugin sirve su propio HTML: un canvas a pantalla completa y un panel de
  errores oculto. Las fuentes listadas en las opciones del plugin las sirve el propio servidor.
- **Los componentes** corren en el motor JS del navegador y hablan con el núcleo a través del
  mismo DOM mínimo que usan dentro del host.
- **En cada frame** la vista previa toma el lote pendiente del DOM, lo aplica al núcleo WASM,
  actualiza y dibuja. Los eventos de puntero sobre el canvas van al núcleo para el hit testing y
  vuelven como eventos del DOM.

## El CSS como módulo virtual

Cuando un componente importa un `.css`, el plugin lo cambia por un módulo virtual (su id no
termina en `.css`, así el manejo de CSS propio de Vite no interviene). El módulo trae la tabla de
estilos compilada y la registra con la ruta del archivo. En un build, esas mismas tablas terminan
dentro de `app.js`.

## La recarga en caliente conserva el estado

- **CSS.** Al guardar una hoja de estilos solo se recompila ese módulo. La tabla nueva reemplaza
  a la anterior en el núcleo con una op `S`; el árbol de nodos no se toca, así que el estado de
  los componentes sigue igual.
- **Componentes.** El Fast Refresh del plugin de React actualiza los componentes cambiados y
  conserva su estado.

## Panel de errores

Los errores del lint de CSS y los lotes del DOM que el núcleo rechaza aparecen en un panel al pie
de la página, con el mismo texto `archivo:línea:columna: mensaje` que en la terminal. Una hoja con
errores igual aplica sus reglas válidas, como en el visor nativo con `ORION_CSS_ERRORS=report`.
Al corregir el archivo, sus errores desaparecen con la siguiente recarga en caliente.

## Backends

El núcleo WASM pide WebGPU primero y usa WebGL2 donde no hay WebGPU. La consola dice cuál está en
uso (`[orion] preview running on ...`). En los dos casos los píxeles salen del mismo código de
renderer que usa el visor nativo.

## Construir el núcleo WASM

`dev.sh build` compila `orion-wasm` para `wasm32-unknown-unknown` y corre `wasm-bindgen` hacia
`packages/orion-preview/wasm`. Esa carpeta es generada y no se sube al repositorio.
`wasm-bindgen-cli` tiene que coincidir con la versión de `wasm-bindgen` en `Cargo.lock`.
