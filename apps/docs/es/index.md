---
layout: home

hero:
  name: Orion
  tagline: Orion es un runtime de UI embebible, con renderizado propio, para crear interfaces de juegos y aplicaciones gráficas con React, TypeScript y CSS.
  actions:
    - theme: brand
      text: Preparar el entorno
      link: /es/getting-started/setup
    - theme: alt
      text: Cómo funciona
      link: /es/architecture/overview
    - theme: alt
      text: GitHub
      link: https://github.com/adoriona/orion

features:
  - title: No es un navegador
    details: Orion implementa un subconjunto validado de la web. Lo que queda fuera es un error con número de línea, nunca algo que se ignora en silencio.
  - title: Su propio pipeline
    details: Un núcleo en Rust mantiene un DOM pequeño, calcula estilos y layout flexbox, coloca el texto y le entrega al host una display list.
  - title: Los mismos píxeles en todas partes
    details: La vista previa es el mismo núcleo compilado a WASM, dibujando con wgpu sobre un canvas.
---

## Qué es

La interfaz se escribe como para la web: componentes de React en TypeScript y archivos CSS
normales. Un plugin de Vite empaqueta los componentes en un solo script y compila el CSS a una
tabla de estilos tipada. En tiempo de ejecución, Orion corre ese script en QuickJS-ng, mantiene el
árbol de nodos, calcula el layout y produce una lista de rectángulos y glifos. El host la dibuja
con su propio renderer o con el de referencia, hecho sobre wgpu.

No hay motor HTML ni web view del sistema. Orion soporta lo que necesitan las interfaces de
juegos y herramientas, lo declara, y rechaza el resto al construir.

## Estado

Orion está en la fase **O0, el esqueleto**: un contador en React corre de forma nativa y en la
vista previa, con el CSS recargando en caliente. Todo puede cambiar. Mira la
[hoja de ruta](./roadmap).

En una GPU de escritorio, el trabajo de UI por frame del contador (JS, estilo, layout y pintado)
ronda los 0,55 ms, y el render unos 0,2 ms.

## Proyecto

- Licencia: Apache-2.0. La fuente incluida, Noto Sans, está bajo la SIL Open Font License.
- Repositorio: [adoriona/orion](https://github.com/adoriona/orion), mantenido por Rivarux y
  DevVago.
- Los paquetes de npm se publican bajo el scope `@adoriona/orion-*`.
