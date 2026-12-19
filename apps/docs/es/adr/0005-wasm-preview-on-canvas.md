# 0005. Vista previa en WASM sobre canvas

- **Estado:** Aceptada
- **Fecha:** 2026-12-16

## Contexto

Quien diseña una UI quiere ver los cambios al instante. Mostrar la UI como HTML normal en el
navegador sería rápido de hacer, pero el layout, el texto y el CSS soportado serían distintos de
lo que dibuja el host, y las diferencias aparecerían tarde.

## Decisión

La vista previa es el núcleo de Orion compilado a WASM (`orion-wasm`), dibujando con el mismo
renderer de wgpu sobre un `<canvas>`. Usa WebGPU y, si no está, WebGL2. Los componentes corren en
el JS del navegador y llegan al núcleo por el mismo DOM mínimo. Puede existir un modo sobre el DOM
del navegador con datos del host simulados para depurar, pero la referencia es el canvas.

## Consecuencias

- La vista previa muestra los mismos píxeles que el visor nativo, errores de CSS incluidos.
- La recarga en caliente del CSS reemplaza las tablas de estilo sin rehacer el árbol de nodos, así
  que el estado sobrevive.
- La vista previa necesita un build WASM del núcleo (`dev.sh build`) y un `wasm-bindgen-cli` de la
  misma versión.
- El código del renderer tiene que mantenerse dentro de lo que permite WebGL2.
