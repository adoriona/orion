# Motores JS

Orion ejecuta el bundle de la UI en QuickJS-ng (a través de `rquickjs` 0.15, en `orion-js`). Esta
página lo mide contra V8 con los mismos bundles, para decidir si se mantiene y cuándo compensaría
un motor con JIT. Medido el 2026-12-19.

## Método

- **Motores**: QuickJS-ng 0.18 (`rquickjs` 0.15, build release); V8 de Node 24 con `--jitless`
  (solo intérprete, el sustituto de las plataformas que prohíben el JIT); V8 de Node 24 con su
  JIT, como techo.
- **Host**: un host de prueba por motor con los mismos globals que instala `orion-js` (el
  preludio, `__orionLog`, `__orionHostCommand`, `__orionHostDeliver`, `__orionTakeOps`,
  `__orionDispatch`). Cada llamada vacía la cola de jobs, como `JsRuntime`. El receptor de ops solo
  cuenta bytes, así que es solo tiempo de JS: sin estilos, layout ni pintado. El host de V8 corre
  el bundle en un contexto `vm` cuyas microtareas se vacían tras cada llamada.
- **Carga**: el `dist/app.js` de cada ejemplo. Compilar es parsear a bytecode (V8 solo hace un
  pre-parseo y compila el resto de forma perezosa durante el montaje, así que hay que comparar
  compilar + montar). Montar es ejecutar el bundle más el primer frame que envía ops, con el estado
  inicial del host entregado. Las actualizaciones son 100 frames, cada uno un clic (`counter`,
  `inventory`, `inventory-vue`, `list`, `menu`) o un cambio de estado del host (`hud`), seguido de
  timers, animation frames y la recogida de ops.
- **Memoria**: heap JS vivo tras un GC forzado (la cifra de V8 incluye unos 4,2 MiB de su propio
  heap) y el pico de RSS del proceso.
- **Ejecuciones**: un proceso por ejecución, 3 ejecuciones, medianas; un caso con dispersión mayor
  de 1,5x tuvo dos ejecuciones más (mediana de 5). `list` se volvió a medir 5 veces tras su rebuild (un clic en la fila
  seleccionada ahora la deselecciona); las cifras cambiaron menos de un 10%. La máquina estaba compartida con otros builds
  (carga media de 5 a 7 en 12 hilos).

## Resultados

Tiempos en ms, medianas.

| Ejemplo         | Compilar (QJS / jitless / JIT) | Carga de bytecode QJS | Montar (QJS / jitless / JIT) | 100 actualizaciones (QJS / jitless / JIT) |
| --------------- | ------------------------------ | --------------------- | ---------------------------- | ----------------------------------------- |
| `counter`       | 18 / 5.1 / 5.1                 | 0.7                   | 1.1 / 7.2 / 7.4              | 21 / 17 / 12                              |
| `hud`           | 24 / 5.9 / 5.0                 | 0.8                   | 2.6 / 9.0 / 8.3              | 58 / 31 / 15                              |
| `inventory`     | 19 / 5.1 / 5.0                 | 0.7                   | 3.4 / 8.8 / 8.9              | 114 / 57 / 21                             |
| `inventory-vue` | 8.8 / 3.1 / 2.8                | 0.4                   | 3.9 / 9.0 / 9.1              | 51 / 28 / 17                              |
| `list`          | 18 / 4.7 / 4.8                 | 0.6                   | 120 / 68 / 38                | 4103 / 1556 / 158                         |
| `menu`          | 18 / 4.9 / 5.0                 | 0.6                   | 1.1 / 6.7 / 7.0              | 40 / 28 / 19                              |

| Ejemplo         | Heap JS vivo MiB (QJS / jitless / JIT) | Pico de RSS MiB (QJS / jitless / JIT) |
| --------------- | -------------------------------------- | ------------------------------------- |
| `counter`       | 0.7 / 4.9 / 5.3                        | 6.3 / 49 / 54                         |
| `hud`           | 0.8 / 5.0 / 5.5                        | 6.2 / 49 / 56                         |
| `inventory`     | 0.9 / 5.1 / 5.6                        | 6.2 / 50 / 62                         |
| `inventory-vue` | 0.7 / 4.8 / 5.3                        | 5.3 / 48 / 53                         |
| `list`          | 10 / 10 / 11                           | 23 / 96 / 110                         |
| `menu`          | 0.7 / 5.1 / 5.7                        | 6.1 / 51 / 61                         |

Micro pruebas de JS puro (ms):

| Prueba                                      | QuickJS-ng | V8 jitless | V8 JIT |
| ------------------------------------------- | ---------- | ---------- | ------ |
| Creación de objetos (200k objetos)          | 87         | 34         | 9.8    |
| Construcción de strings (200k trozos)       | 53         | 23         | 14     |
| Ida y vuelta JSON (500 filas, 50 veces)     | 118        | 23         | 24     |
| Diff de DOM virtual de 500 filas (50 veces) | 265        | 86         | 23     |

## Qué significa para Orion

- **Mantener QuickJS-ng.** En las pantallas reales una actualización cuesta de 0,2 a 1,1 ms de JS,
  muy dentro de un frame de 16,7 ms, con un proceso de 6 MiB y menos de 1 MiB de heap JS. V8
  necesita unos 45 MiB antes de cargar nada. El intérprete es unas 2x más lento que V8 sin JIT en
  estos bundles y de 2,5 a 5x en las micro pruebas (JSON es la mayor diferencia), algo que el
  presupuesto del frame absorbe.
- **Distribuir bytecode.** Compilar un bundle de 150 KB tarda unos 18 ms; cargar el mismo código
  como bytecode de QuickJS tarda 0,7 ms (180 KB). El tiempo hasta el primer frame baja de unos
  19 ms a menos de 2 ms en los ejemplos pequeños. El bytecode depende de la versión de QuickJS, así
  que el build lo escribiría junto a `app.js` y el runtime volvería al código fuente si no
  coincide.
- **Los re-renders grandes son primero un problema de la app.** La versión de `list` medida aquí
  volvía a renderizar las 500 filas en cada clic: 41 ms por actualización en QuickJS-ng y 16 ms en
  V8 sin JIT, ambos por encima del presupuesto. Casi todo ocurre dentro del manejador del clic,
  donde React renderiza de forma síncrona. `orion-demo --timings` ahora cuenta ese manejador en el
  frame del clic (al principio no lo hacía y escondía este costo); ahí el clic completo costaba
  43 ms. `apps/list` ahora memoriza sus filas y el mismo clic cuesta 5,8 ms en QuickJS-ng: filas
  memorizadas o una lista virtual lo arreglan en cualquier motor.
- **Cuándo importaría un JIT.** Solo donde el JIT está permitido (escritorio), y solo en pantallas
  que ejecutan mucho JS por frame (listas grandes reconstruidas en cada frame, cálculo de datos o
  JSON pesado en la UI). Ahí V8 con JIT es unas 25x más rápido que QuickJS-ng (1,6 ms por
  actualización de `list`; de 2 a 5x en los otros ejemplos). Sería un backend opcional de escritorio detrás de la interfaz de
  `orion-js`, no un reemplazo: las consolas y los móviles que prohíben el JIT seguirían usando un
  intérprete.

## Motores pendientes

Hermes y quickjs-oxide aún no están medidos: ambos necesitan descargas de terceros que no se han
aprobado. Hermes es el más interesante, como intérprete pensado para bytecode compilado de
antemano.
