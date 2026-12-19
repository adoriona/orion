# 0003. DOM mínimo declarado, React primero

- **Estado:** Aceptada
- **Fecha:** 2026-12-16

## Contexto

La gente quiere escribir UIs con los frameworks que ya conoce. Cada framework habla con la página
a través del DOM, pero implementar el DOM entero convertiría a Orion en un navegador, y un DOM que
crece a pedido suele terminar siéndolo igual.

## Decisión

Orion expone un DOM chico y declarado (`@adoriona/orion-dom`): elementos y nodos de texto,
`insertBefore`, `removeChild`, atributos, `textContent` y listeners de eventos con burbujeo. Cada
cambio se encola y viaja al núcleo una vez por frame en un solo lote. Los frameworks se conectan
con adaptadores encima. React va primero (`@adoriona/orion-react`, sobre `react-reconciler`); Vue,
Solid y Preact llegan después por el mismo DOM.

Cada función del núcleo tiene que funcionar con React y al menos un framework más.

## Consecuencias

- La superficie del DOM es chica y está documentada; lo que queda fuera falla con claridad en
  desarrollo.
- El segundo framework mantiene honesto al DOM: ninguna función puede depender de detalles
  internos de React.
- Las ayudas propias de cada framework viven en su adaptador, no en el núcleo.
