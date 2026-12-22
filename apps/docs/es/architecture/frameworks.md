# Frameworks

Cada adaptador habla con el mismo DOM mínimo (`@adoriona/orion-dom`, ver
[ADR 0003](../adr/0003-minimal-dom-react-first)), así que el núcleo, el CSS, la vista previa y el
puente con el host se comportan igual sin importar en qué está escrita la UI. React fue el
primero; le siguen Vue, Solid y Preact. La regla para el núcleo: cada función debe andar con React
y al menos otro framework, y los ejemplos lo prueban en las corridas headless de `dev.sh check`.

| Framework | Paquete                  | Cómo renderiza                                            | Ejemplo                |
| --------- | ------------------------ | --------------------------------------------------------- | ---------------------- |
| React     | `@adoriona/orion-react`  | host config de react-reconciler                           | `apps/counter` y otros |
| Vue       | `@adoriona/orion-vue`    | `createRenderer` de `@vue/runtime-core`                   | `apps/inventory-vue`   |
| Solid     | `@adoriona/orion-solid`  | `createRenderer` de `solid-js/universal`                  | `apps/counter-solid`   |
| Preact    | `@adoriona/orion-preact` | Preact mismo, sobre los nodos de Orion (sin renderizador) | `apps/counter-preact`  |

`apps/inventory` y `apps/inventory-vue` comparten el mismo CSS y el host de ejemplo, y dibujan los
mismos píxeles en el demo nativo.

## El puente con el host en cada framework

Cada adaptador exporta los mismos tres nombres sobre `@adoriona/orion-host`; solo la forma del
estado sigue al framework.

| Framework | `useHostState(key)` devuelve   | `useHostEvent(name, fn)`             | `useHostCommand(name)`      |
| --------- | ------------------------------ | ------------------------------------ | --------------------------- |
| React     | el valor (vuelve a renderizar) | escucha mientras está montado        | `(args) => Promise<result>` |
| Vue       | un shallow ref                 | escucha hasta que se libera el scope | igual                       |
| Solid     | un accessor de señal           | escucha hasta el cleanup del owner   | igual                       |
| Preact    | el valor (vuelve a renderizar) | escucha mientras está montado        | igual                       |

Los cuatro aceptan un selector como segundo argumento, `useHostState(key, select)`, y entonces
siguen solo la parte que elige ([solo lo que cambió](./host-bridge#solo-lo-que-cambió)).

## Configuración

El `vite.config.ts` de cada ejemplo suma el plugin propio del framework junto a `orion()`:

- **React**: `@vitejs/plugin-react`; `createRoot().render(<App />)`.
- **Vue**: `@vitejs/plugin-vue` para componentes de un solo archivo; `createApp(App).mount()`. El
  plugin de Orion apunta `vue` a `@adoriona/orion-vue`, que reexporta el runtime de Vue, así las
  plantillas compiladas usan el renderizador de Orion y no el del navegador.
- **Solid**: `vite-plugin-solid` con `solid: { generate: "universal", moduleName:
"@adoriona/orion-solid" }`; `render(() => <App />)`.
- **Preact**: sin plugin, solo `oxc: { jsx: { runtime: "automatic", importSource: "preact" } }`;
  `render(<App />)`. Se escribe `class`, no `className`.

`mount()` y `render()` usan la raíz de la UI salvo que reciban otro elemento de Orion. En los
archivos TypeScript de un ejemplo que no es React, una línea `/** @jsxImportSource solid-js */`
(o `preact`) elige los tipos de JSX, porque el `tsconfig.json` del repositorio usa los de React.

## Qué ofrece el DOM mínimo

Los adaptadores solo usan: `createElement`, `createElementNS` y `createTextNode` en `document`;
`insertBefore`, `appendChild`, `removeChild`, `remove`; `setAttribute`, `removeAttribute`;
`style`; `addEventListener`, `removeEventListener` (los listeners reciben el elemento como `this`);
`textContent`, `data`/`nodeValue`; `parentNode`, `firstChild`, `nextSibling`; y `ownerDocument`,
que Preact usa para crear nodos. Las props de eventos que no se soportan avisan una vez. La prop
`style` acepta los valores que cambian mientras la pantalla corre:
[estilos en línea](./css#estilos-en-linea).

Vue y Solid insertan nodos de texto vacíos como anclas y marcadores (los comentarios de Vue
también se vuelven texto vacío). Un nodo de texto creado vacío queda fuera del núcleo hasta que
recibe texto, así esas anclas nunca son elementos de layout ni suman un gap de flex o grid.
