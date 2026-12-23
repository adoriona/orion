# Visión general de la arquitectura

Orion tiene dos mitades. Al construir, Vite convierte tus componentes y tu CSS en un bundle. En
tiempo de ejecución, un núcleo en Rust corre ese bundle y produce una display list que el host
dibuja.

## Capas

```mermaid
flowchart TB
  subgraph build["Al construir (Node)"]
    src["Componentes (TSX) y CSS"]
    vite["@adoriona/orion-vite<br/>bundle + compilador y lint de CSS"]
    dist["dist/: app.js, orion.json, fuentes"]
    src --> vite --> dist
  end

  subgraph runtime["En ejecución (dentro del host)"]
    react["@adoriona/orion-react<br/>react-reconciler"]
    dom["@adoriona/orion-dom<br/>DOM mínimo, cola de ops"]
    js["orion-js<br/>QuickJS-ng con rquickjs"]
    core["orion-core<br/>DOM, estilo, layout, texto, pintado, input"]
    list["Display list"]
    renderer["Renderer<br/>orion-wgpu o el del host"]
    react --> dom
    dom -- "ops (JSON)" --> js
    js --> core
    core --> list --> renderer
  end

  dist --> js
  host["Host: ventana, reloj, input"] --> js
```

| Pieza           | Lenguaje   | Qué hace                                                                                                                                        |
| --------------- | ---------- | ----------------------------------------------------------------------------------------------------------------------------------------------- |
| `orion-core`    | Rust       | Árbol de nodos, cascada de estilos, layout con Taffy, texto con fontdue, pintado a una display list, hit testing. Sin GPU ni sistema operativo. |
| `orion-js`      | Rust       | Runtime de QuickJS-ng con rquickjs: timers, `requestAnimationFrame`, `console`, y el puente que lleva los lotes del DOM al núcleo.              |
| `orion-wgpu`    | Rust       | Renderer de referencia: rectángulos instanciados dibujados con campos de distancia (SDF) y un atlas de glifos.                                  |
| `orion-wasm`    | Rust       | El build de la vista previa: núcleo y renderer sobre un `<canvas>` con WebGPU, o WebGL2 donde no hay WebGPU.                                    |
| `orion-capi`    | Rust       | API en C para los hosts (`orion.h`, `orion.hpp`), ver [API de C](./c-api).                                                                      |
| `orion-dom`     | TypeScript | El DOM mínimo que ven los frameworks. Encola cada cambio.                                                                                       |
| `orion-react`   | TypeScript | Renderer de React 19 sobre `react-reconciler` 0.34.                                                                                             |
| `orion-vite`    | TypeScript | Plugin de Vite: compilador y lint de CSS, servidor de vista previa, bundle en `dist/`.                                                          |
| `orion-host`    | TypeScript | El lado de la UI del puente con el host: suscripciones al estado, eventos, comandos y mocks para la vista previa.                               |
| `orion-preview` | TypeScript | La parte de navegador de la vista previa.                                                                                                       |

## Un frame

El host maneja el bucle. En cada frame llama a `UiRuntime::update(now)` y después dibuja.

```mermaid
sequenceDiagram
  participant H as Host
  participant J as orion-js (QuickJS-ng)
  participant C as orion-core
  participant R as Renderer
  H->>J: tick(now): timers y luego callbacks de requestAnimationFrame
  J->>J: React aplica cambios al DOM mínimo (ops en cola)
  H->>J: takeOps()
  J-->>H: un lote JSON, o nada
  H->>C: apply(lote)
  H->>C: update(): estilo, layout, pintado (solo lo sucio)
  C-->>H: display list (rects y glifos) + bitmaps de glifos nuevos
  H->>R: sube los glifos y dibuja la lista
```

1. **tick.** El reloj de JS avanza a `now`. Corren los timers vencidos (con un tope por frame,
   para que un timer que se reprograma a 0 ms no trabe el frame) y después los callbacks de
   animación.
2. **takeOps.** Todos los cambios al DOM desde el frame anterior salen de JS como un solo arreglo
   JSON. Las hojas de estilo cambiadas van primero.
3. **apply.** El núcleo aplica el lote en orden y marca como sucios el estilo, el layout y el
   pintado.
4. **update.** Solo corre lo que está sucio. Si nada cambió, no hay estilo, ni layout, ni
   pintado.
   Cada nodo lleva marcas (reestilo, estilo de layout, hijos, texto) que ponen las ops y los
   cambios de `:hover`/`:active`; el reestilo visita solo los nodos marcados, y a sus hijos
   cuando cambió un valor heredado, y el árbol de layout se resincroniza solo en esos nodos, así
   que Taffy reutiliza el layout cacheado de todo lo demás. Un clic en la lista de 500 filas
   (`apps/list`, con filas memorizadas) cuesta unos 5,8 ms para todo el frame, manejador JS
   incluido, en vez de 37 ms con reestilo y relayout completos.
5. **display list.** Una lista plana de rectángulos con bordes y esquinas redondeadas y de quads
   de glifos, en píxeles físicos, más los bitmaps de glifos que el host todavía no tiene.
6. **renderer.** El host dibuja la lista. `orion-wgpu` lo hace en una sola llamada de dibujo
   instanciada.

## Formato de las ops

| op  | argumentos                   | significado                                 |
| --- | ---------------------------- | ------------------------------------------- |
| `c` | id, tag                      | createElement                               |
| `t` | id, texto                    | createTextNode                              |
| `i` | padre, hijo, antes de o null | insertBefore / appendChild                  |
| `r` | padre, hijo                  | removeChild (libera el subárbol)            |
| `a` | id, nombre, valor            | setAttribute                                |
| `x` | id, nombre                   | removeAttribute                             |
| `s` | id, texto                    | nodeValue / textContent de un nodo de texto |
| `S` | clave, tabla                 | reemplaza la hoja de estilos `clave`        |

Los ids de nodo los elige el lado de JS. La raíz tiene el id fijo `0`, así JS puede usarla sin
ningún intercambio previo. Un lote de ejemplo:

```json
[
  ["c", 1, "div"],
  ["a", 1, "class", "panel"],
  ["t", 2, "Hola"],
  ["i", 1, 2, null],
  ["i", 0, 1, null]
]
```

## Eventos

El input va en sentido contrario. El host le pasa al núcleo los movimientos, pulsaciones y
liberaciones del puntero; el núcleo hace hit testing sobre el árbol ya maquetado y actualiza
`:hover` y `:active`. Los eventos resultantes (`pointerenter`, `pointerleave`, `pointerdown`,
`pointerup`, `click`) vuelven a JS con `dispatch(id, type, x, y)`. El burbujeo ocurre en JS,
siguiendo `parentNode`, así que `stopPropagation` y `preventDefault` se comportan como se espera;
`pointerenter` y `pointerleave` no burbujean. Los handlers de React como `onClick` y `onPointerEnter` se mapean a esos eventos.

## Mediciones

En O0, en una GPU de escritorio, el contador cuesta unos 0,55 ms por frame entre JS, estilo,
layout y pintado, y unos 0,2 ms de render.
