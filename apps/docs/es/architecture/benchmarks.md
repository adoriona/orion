# Mediciones

Tres pantallas de referencia, cada una medida de tres formas: Orion nativo, la vista previa wasm
de Orion en un navegador y la misma app de React dibujada por el motor DOM y CSS del propio
navegador. El objetivo es una línea base para la hoja de ruta, no una cifra de marketing: cada
columna paga cosas distintas y las notas de abajo dicen cuáles.

## Pantallas

| Pantalla | Código      | Qué exige                                                               |
| -------- | ----------- | ----------------------------------------------------------------------- |
| HUD      | `apps/hud`  | árbol pequeño, estado del host que cambia cada frame, avisos            |
| Lista    | `apps/list` | 500 filas de cuatro columnas en una caja de 400 px con `overflow-y`     |
| Menú     | `apps/menu` | menú de pausa que alterna árabe (RTL), tailandés e inglés; tres fuentes |

## Columnas

- **Orion nativo**: `orion-demo --headless` en release sobre la GPU (wgpu, Vulkan), 800x600. El
  motor JS es QuickJS.
- **Orion wasm**: la vista previa (`@adoriona/orion-preview`, WebGL2) compilada para producción
  como página estática que carga el mismo `dist/app.js` que el demo nativo. React corre en el
  motor JS del navegador; estilos, layout y pintado corren en el núcleo wasm.
- **React DOM**: el mismo `App.tsx` y `style.css` compilados con `react-dom` (producción), con un
  reset que iguala los valores por defecto de Orion (`box-sizing: border-box`,
  `display: block`). El navegador hace estilos, layout y pintado. Es la referencia web limpia; el
  `?mode=dom` de la vista previa quedó fuera porque recalcula estilos en JS encima del navegador
  y no mide ningún motor por separado.

Las tres dibujan los mismos píxeles (comprobado lado a lado antes de medir).

## Método

- **Primer frame**: nativo, desde que se lee `orion.json` hasta el final del primer frame (sin
  crear el dispositivo GPU; contándolo, del arranque del proceso al primer frame van 290 a
  460 ms). Navegador, desde el inicio de la navegación hasta el frame posterior a la primera
  aparición de la UI; incluye descargar y compilar el núcleo wasm de 6,9 MB y las fuentes.
- **Clic**: trabajo desde el clic hasta el siguiente frame, sin contar la espera de vsync.
  Nativo, el tiempo `update + render` del frame del clic (`--timings`, que incluye el manejador
  del clic). Navegador, el tiempo en los manejadores de puntero y clic más el trabajo del hilo
  principal en el siguiente frame (callbacks de rAF, estilos, layout, pintado), medido en la
  página con la Performance API. 20 clics por ejecución (lista: una fila distinta en cada clic),
  mediana.
- **Frame en reposo**: nativo, mediana de `update + render` entre los frames 60 y 600 (el bucle
  nativo redibuja cada frame). Navegador, mediana del tiempo del hilo principal por frame
  durante 2 s.
- **Frame de scroll** (lista): 6 px por frame. Nativo `--scroll 6`; navegador, eventos de rueda
  por el protocolo de DevTools, tiempo del hilo principal por frame.
- **Memoria pico**: nativo, RSS máximo (`/usr/bin/time -v`). Navegador, RSS pico del proceso de
  renderizado de la página más el proceso de GPU. Ambos incluyen mapeos del driver de la GPU.
- Cada caso se ejecutó 3 veces; las tablas muestran medianas. Las ejecuciones crudas, los
  scripts y las gráficas quedan fuera del repositorio.

Máquina: AMD Ryzen 5 3600 (6 núcleos, 12 hilos), 32 GB de RAM, NVIDIA RTX 2060 (driver 595),
Linux 7.0, Chrome 156 headless con GPU (ANGLE sobre Vulkan). Carga media durante las
ejecuciones: 1,4 a 5,8 sobre 12 hilos (había otros trabajos corriendo).

## Resultados (mediana de 3 ejecuciones)

| Pantalla | Columna      | Primer frame (ms) | Clic (ms) | Frame en reposo (ms) | Frame de scroll (ms) | RSS pico (MB) |
| -------- | ------------ | ----------------: | --------: | -------------------: | -------------------: | ------------: |
| HUD      | Orion nativo |                40 |      1,06 |                 0,11 |                    - |           180 |
| HUD      | Orion wasm   |               423 |      1,31 |                 0,13 |                    - |           414 |
| HUD      | React DOM    |               213 |      0,78 |                 0,09 |                    - |           364 |
| Lista    | Orion nativo |               210 |      8,30 |                 0,12 |                 0,29 |           208 |
| Lista    | Orion wasm   |               531 |      3,53 |                 0,14 |                 0,84 |           446 |
| Lista    | React DOM    |               204 |      1,81 |                 0,07 |                 0,15 |           388 |
| Menú     | Orion nativo |                53 |      0,67 |                 0,11 |                    - |           190 |
| Menú     | Orion wasm   |               440 |      0,78 |                 0,07 |                    - |           416 |
| Menú     | React DOM    |               256 |      0,20 |                 0,06 |                    - |           359 |

Heap de JS tras las ejecuciones (solo navegador): wasm 2,9 a 5,0 MB, React DOM 1,4 a 2,7 MB. La
memoria lineal del núcleo wasm no entra en esa cifra.

## Notas

- **El clic de la lista es un coste del motor JS.** La misma actualización de React tarda 8,3 ms
  en nativo frente a 3,5 ms en la vista previa wasm, donde React corre en un motor con JIT y solo
  estilos, layout y pintado son de Orion. QuickJS no tiene JIT, así que las reconciliaciones
  grandes de React son el cuello de botella nativo (ver [Motores JS](./js-engines)); memoizar
  las filas ya lo bajó de unos 150 ms.
- **Arrancar es barato en nativo.** Una pantalla pequeña aparece 40 a 50 ms después de cargar el
  bundle. Los 210 ms de la lista son montar 500 filas (unos 5.500 nodos) a través de QuickJS. La
  vista previa wasm paga descargar y compilar el núcleo en cada carga, lo cual está bien para una
  herramienta de desarrollo.
- **Los costes por frame están todos muy por debajo del milisegundo**, salvo la vista previa
  wasm al hacer scroll. El navegador hace scroll en su hilo compositor, así que su cifra del hilo
  principal deja fuera trabajo que el nativo sí cuenta (los tiempos nativos incluyen enviar a la
  GPU y esperarla).
- **La memoria nativa es más o menos la mitad** de la que necesita el navegador para la misma
  pantalla (dos procesos). Buena parte del RSS nativo probablemente son mapeos del driver de la
  GPU, no Orion en sí.
- También se registró el tiempo de CPU de todo el navegador por frame (todos los procesos, desde
  `/proc`): 0,2 a 0,8 ms por frame en reposo. Lo domina la maquinaria de frames del propio
  navegador y el arnés de medición, así que no está en la tabla.

## Un frame con un cambio

El coste de un valor del host que cambia, en la CPU y sin la GPU: desde `set_state` hasta el final
del último `update`, de 560 a 2.400 cambios por caso, en la misma máquina. _En caliente_ cambia un
valor en cada frame; _en frío_ deja entre dos cambios 8 ms de otro trabajo que vacía las cachés,
que es lo que hace un juego. El HUD grande tiene 122 nodos de React y pide sus valores con un
comando, así que cada cambio necesita dos updates. Las filas de estilo en línea mueven o ensanchan
una de 125 cajas con la prop `style` en React.

| Caso                 | En caliente: mediana / p99 (ms) | En frío: mediana / p99 (ms) | En frío, antes (ms) |
| -------------------- | ------------------------------: | --------------------------: | ------------------: |
| HUD, un texto        |                     0,17 / 0,23 |                 0,40 / 0,45 |         0,46 / 0,55 |
| HUD, una barra       |                     0,50 / 0,92 |                 0,76 / 0,93 |         0,81 / 1,37 |
| HUD grande, un texto |                     0,39 / 1,18 |                 0,74 / 0,96 |         2,19 / 3,33 |
| `transform` en línea |                     0,16 / 0,18 |                 0,42 / 0,47 |                   - |
| `width` en línea     |                     0,18 / 0,20 |                 0,48 / 0,52 |                   - |

En qué se va el tiempo del HUD grande, en frío:

| Parte                                          | Antes (ms) | Ahora (ms) |
| ---------------------------------------------- | ---------: | ---------: |
| Script: el framework y los componentes         |       2,04 |       0,58 |
| Script: timers, frames de animación, tomar ops |       0,05 |       0,05 |
| Entrada de valores, comandos, aplicar ops      |       0,02 |       0,02 |
| Estilos                                        |     < 0,01 |     < 0,01 |
| Layout (con el shaping del texto)              |       0,13 |       0,07 |
| Shaping del texto                              |       0,05 |       0,03 |
| Lista de dibujo                                |       0,04 |       0,04 |

- **Lo que más cuenta es renderizar menos.** El HUD grande leía su reloj en lo alto, así que todos
  los nodos volvían a renderizar por un texto. Ahora solo lo hacen los componentes que muestran la
  hora ([solo lo que cambió](./host-bridge#solo-lo-que-cambió)).
- **Los frames lentos eran el recolector de basura.** Una pasada tarda alrededor de 1 ms y caía
  sobre un frame con cambios cada 10 a 15 cambios. Ahora el runtime recolecta en un update en el
  que no pasa nada, cuando ya hubo 32 updates con cambios. Una UI que cambia en todos los frames
  no le da ese momento, y el motor recolecta por su cuenta: ese es el p99 en caliente.
- **Un texto del mismo tamaño se salta el layout**, y un texto de una línea pasa por el shaping una
  vez.

## Preguntas abiertas

- RmlUi y Ultralight son los pares nativos obvios, pero no se midieron: ambos requieren una
  descarga de terceros (y, en el caso de Ultralight, una licencia) que aún no está aprobada.
- Una ejecución en lavapipe (Vulkan por software, como en CI) mostraría cuánto del coste por
  frame nativo depende de la GPU.
