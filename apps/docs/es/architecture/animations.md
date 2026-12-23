# Animaciones

Orion anima con transiciones CSS y `@keyframes`. Dan a botones, anillos de foco y paneles la pequeña
respuesta que necesita una pantalla de juego, y corren en el núcleo, así que todos los hosts las
tienen sin código.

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

- Propiedades: `opacity`, `color`, `background-color`, `border-color`, `transform` y `-orion-tint`, o
  `all`.
- `transition` y sus longhands `transition-property`, `transition-duration`,
  `transition-timing-function` y `transition-delay`, cada una con una lista separada por comas
  como en CSS.
- Curvas: `linear`, `ease`, `ease-in`, `ease-out`, `ease-in-out` y `cubic-bezier()`.
- Un cambio en medio de una transición parte del valor actual.
- Las transiciones empiezan con cualquier cambio de estilo: una clase desde la UI, `:hover`,
  `:active`, `:focus`.

## Transform

```css
.badge {
  transform: translate(-50%, 0) rotate(-8deg) scale(1.2);
  transform-origin: bottom left;
}
```

- Funciones: `translate()`, `translateX()` y `translateY()` en `px`, `em` o `%` del tamaño del
  propio elemento; `scale()`, `scaleX()` y `scaleY()` con números o porcentajes, los negativos dan la
  vuelta; `rotate()` en `deg`, `turn`, `rad` o `grad`. `skew()`, `matrix()` y las funciones 3D son
  errores del lint.
- Varias funciones se aplican de derecha a izquierda, como en CSS. `transform-origin` acepta uno o
  dos valores, una longitud, un porcentaje o un lado, y es el centro si no dices otra cosa.
- El elemento y lo que tiene dentro se mueven al dibujarse y al calcular los toques, y su espacio en
  el layout queda donde estaba. Las cajas que pide el host son el rectángulo recto que rodea al
  girado.
- Entre dos valores, las funciones del mismo tipo cambian una a una, así que de `rotate(0deg)` a
  `rotate(360deg)` hay una vuelta entera; las listas que no coinciden pasan por sus matrices.
- El texto que solo crece por igual se dibuja a su nuevo tamaño. Mientras una escala se mueve, y
  siempre que el texto esté girado o estirado, se estiran las letras dibujadas a su tamaño normal.

## Keyframes

```css
.beacon {
  animation: pulse 900ms ease-in-out infinite alternate;
}
@keyframes pulse {
  from {
    transform: scale(1);
  }
  to {
    transform: scale(1.2);
    opacity: 0.6;
  }
}
```

- `animation` y sus longhands: nombre, duración, curva, espera, repeticiones (un número o
  `infinite`), dirección, relleno y estado. Un elemento puede tener varias, separadas por comas;
  gana la última donde tocan la misma propiedad.
- `@keyframes` acepta `from`, `to` y porcentajes, y anima las mismas propiedades que las
  transiciones. Una propiedad que falta en `from` o en `to` empieza o termina en el estilo del propio
  elemento. `animation-timing-function` dentro de un keyframe vale para el camino al siguiente.
- El nombre tiene que estar en el mismo archivo CSS que su `@keyframes`; el lint avisa de uno mal
  escrito.
- Una animación empieza cuando el elemento aparece o recibe la `animation`, y sigue con otros cambios
  de estilo. Para empezarla otra vez, quita la clase y vuelve a ponerla, o da al elemento otra `key`.
  Ocultar un padre con `display: none` y volver a mostrarlo no la reinicia.
- Mientras se ve una animación sin fin se dibuja cada frame, pero el layout no corre.
- La vista previa `dom` salta entre tintes en vez de mezclarlos.

## Valores desde el código

`style` pone una posición, un tamaño, una opacidad o un transform desde el código, con la
`transition` del propio elemento o frame a frame con `requestAnimationFrame`; mira
[estilos en línea](./css#estilos-en-linea). La opacidad y el transform nunca corren el layout.

## Tiempo y frames

El host avanza el tiempo con `Ui::advance(dt_ms)` (parte de `orion_update` en C), y
`Ui::animating()` sigue en true mientras corre una transición, una animación o un fling, así que un host que solo
redibuja con la entrada sabe que debe seguir.

## Movimiento reducido

`Ui::set_reduced_motion(true)` (`orion_set_reduced_motion` en C) hace que cada transición salte a
su valor final y cada animación a su final; una sin fin no se reproduce. Los hosts pasan el ajuste del sistema o una opción del juego. La vista previa sigue
el `prefers-reduced-motion` del navegador.
