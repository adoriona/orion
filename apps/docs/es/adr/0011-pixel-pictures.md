# 0011. Imágenes de píxeles

- **Estado:** Aceptada
- **Fecha:** 2026-12-23

## Contexto

Los juegos dibujan imágenes pequeñas a varias veces su tamaño. Orion siempre las suaviza y salen
borrosas. Además, un anfitrión que toma un trozo de una hoja sin cuidado muestra en el borde una
línea del trozo vecino.

El muestreo al más cercano no basta: con una escala que no es entera, unos píxeles salen más anchos
que otros y la imagen tiembla al moverse.

## Decisión

- La propiedad es la del navegador: `image-rendering: auto | pixelated`, se hereda y vale `auto` por
  defecto. La leen `<img>` y `border-image`. El linter rechaza otros valores.
- `pixelated` significa: cada téxel es un cuadrado liso, y solo el píxel de pantalla que cruza un
  borde mezcla sus dos téxeles. No hace falta otro muestreador: el lineal se mueve al centro del
  téxel, salvo a medio píxel de pantalla de sus bordes.

  ```wgsl
  let edge = floor(texel + 0.5);
  let sharp = edge + clamp((texel - edge) / max(fwidth(texel), vec2(1e-5)), vec2(-0.5), vec2(0.5));
  ```

- Cada imagen dibujada lleva la respuesta: `pixelated` en `DrawItem::Image` y en `OrionDrawItem`. Es
  una petición: un anfitrión que no pueda la dibuja suavizada. La interfaz C sube de versión, y un
  anfitrión compilado para otra se rechaza con un mensaje que pide compilarlo de nuevo.
- Todo anfitrión toma sus muestras dentro de `source`, a medio téxel del borde. El dibujo por GPU ya
  lo hace; la guía para anfitriones lo dice y el ejemplo de C++ lo cumple.
- La vista previa en canvas usa el dibujo por GPU. El modo DOM deja la propiedad al navegador.

## Consecuencias

- Una pantalla escrita para un navegador conserva su aspecto, sin nombres propios.
- Un anfitrión con su propio dibujo necesita una marca por dibujo, o dos muestreadores.
- Una imagen dibujada por debajo de su tamaño no gana nada con `pixelated`: ahí el navegador pierde téxeles.
- Pruebas: el estilo en el núcleo, un elemento en la interfaz C, y una imagen a 3 y a 2,5 veces su
  tamaño en el dibujo por GPU, con un vecino de otro color que no debe aparecer.
