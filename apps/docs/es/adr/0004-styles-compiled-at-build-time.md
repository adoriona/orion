# 0004. Estilos compilados al construir

- **Estado:** Aceptada
- **Fecha:** 2026-12-16

## Contexto

Un parser de CSS y una cascada en tiempo de ejecución cuestan tiempo y memoria en cada
dispositivo, y una propiedad no soportada que se ignora en silencio es un bug que solo se ve en
pantalla. Orion soporta solo un subconjunto de CSS, así que quien escribe estilos tiene que
enterarse en el momento cuando se sale de él.

## Decisión

El plugin de Vite compila cada hoja de estilos a una tabla tipada al construir: selectores
partidos en compuestos, valores tipados y shorthands expandidos. El núcleo nunca interpreta CSS;
carga las tablas con la op `S`. Todo lo que queda fuera del
[subconjunto soportado](../architecture/css) es un error de build con su línea y columna.

## Consecuencias

- Sin parser de CSS en el núcleo y sin costo de parseo en tiempo de ejecución.
- El lint y el compilador son el mismo código, así que no pueden contradecirse.
- El subconjunto soportado es público y se hace cumplir; cada función nueva de CSS necesita un
  cambio en el compilador y otro en el núcleo.
- Los estilos no se pueden armar con strings en tiempo de ejecución. Las props `style` en línea
  no están soportadas.
