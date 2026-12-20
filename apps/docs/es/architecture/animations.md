# Animaciones

Orion anima con transiciones CSS. Dan a botones, anillos de foco y paneles la pequeña respuesta
que necesita una pantalla de juego, y corren en el núcleo, así que todos los hosts las tienen sin
código.

## Transiciones

```css
.button {
  transition:
    background-color 120ms ease-out,
    transform 120ms ease-out;
}
.button:focus-visible {
  background-color: #4b7cff;
  transform: translateY(-2px);
}
```

- Propiedades: `opacity`, `color`, `background-color`, `border-color` y `transform`, o `all`.
- `transition` y sus longhands `transition-property`, `transition-duration`,
  `transition-timing-function` y `transition-delay`, cada una con una lista separada por comas
  como en CSS.
- Curvas: `linear`, `ease`, `ease-in`, `ease-out`, `ease-in-out` y `cubic-bezier()`.
- Un cambio en medio de una transición parte del valor actual.
- Las transiciones empiezan con cualquier cambio de estilo: una clase desde la UI, `:hover`,
  `:active`, `:focus`.

## Transform

`transform` acepta `translate()`, `translateX()` y `translateY()` en `px`, `%` (del tamaño del
propio elemento) o `em`. El elemento se mueve al dibujarse y al calcular los toques, y su espacio
en el layout queda donde estaba, como en CSS. La escala y la rotación todavía no se soportan.

## Tiempo y frames

El host avanza el tiempo con `Ui::advance(dt_ms)` (parte de `orion_update` en C), y
`Ui::animating()` sigue en true mientras corre una transición o un fling, así que un host que solo
redibuja con la entrada sabe que debe seguir.

## Movimiento reducido

`Ui::set_reduced_motion(true)` (`orion_set_reduced_motion` en C) hace que cada transición salte a
su valor final. Los hosts pasan el ajuste del sistema o una opción del juego. La vista previa sigue
el `prefers-reduced-motion` del navegador.

## Todavía no

`@keyframes` y `animation` siguen en la lista posterior del contrato de CSS; el lint de CSS los
nombra.
