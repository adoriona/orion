# Imágenes

`<img src>` muestra una imagen. Puede venir del bundle de la UI o del host.

## Desde el bundle

```tsx
import potion from "./icons/potion.png";

<img className="icon" src={potion} />;
```

- Solo PNG. `vite build` escribe los imports en la carpeta `pictures/` del bundle; los archivos de la
  carpeta `public/` de la UI se copian tal cual al bundle y se usan por ruta
  (`src="/icons/sword.png"`).
- Las rutas son relativas a la carpeta del bundle y no pueden salir de ella. Un archivo que falta o
  está roto se avisa una sola vez en el log y el elemento no ocupa espacio.
- El tamaño de la imagen es el tamaño intrínseco del elemento. Si en el CSS solo se fija `width` o
  `height`, el otro lado mantiene la proporción de la imagen. El padding y `border-radius` se
  aplican.

## Leer antes de tiempo

Las imágenes del bundle se leen en hilos propios. Un cuadro solo espera las que dibuja: así una
pantalla nunca se abre con huecos, pero las imágenes grandes frenan su primer cuadro. Un `<img>`
dentro de un `display: none` también se lee y nadie lo espera, como en un navegador. Nombra así las
imágenes de una pantalla un poco antes de abrirla:

```tsx
<div style={{ display: "none" }}>
  <img src={map} />
</div>
```

Una imagen leída se queda, aunque ningún elemento la muestre.

## Desde el host

Un `src` que empieza con `host:` nombra una imagen que da el host, por ejemplo el retrato de un
personaje que ya tiene como textura:

```tsx
<img className="coin" src="host:coin" />
```

El host la registra con `Ui::set_image(src, width, height, pixels)` (`orion_set_image` en C):

- Con píxeles RGBA, Orion la sube y la dibuja como una imagen del bundle.
- Sin píxeles, Orion solo calcula la caja, y la lista de dibujo trae un elemento de imagen con ese
  id; el host dibuja ahí su propia textura (`ORION_DRAW_KIND_IMAGE`).

`Ui::missing_images()` lista las imágenes que nombra un `<img>` o una hoja de estilos y que nadie ha
dado todavía, para que un host pueda cargarlas cuando hagan falta.

## Un trozo de una imagen

Una hoja guarda muchos iconos en un archivo. `object-view-box` muestra uno de ellos y le da al
elemento el tamaño de ese trozo:

```css
.key {
  object-view-box: xywh(96px 0 32px 32px);
}
```

- `xywh(x y ancho alto)` o `inset(arriba derecha abajo izquierda)`, en píxeles de la imagen o en `%`
  de su lado. `none` muestra la imagen entera.
- Una celda que sale de los datos va en el estilo propio del elemento:

  ```tsx
  <img src={icons} style={{ objectViewBox: "xywh(96px 0 32px 32px)" }} />
  ```

  Pasar a otra celda del mismo tamaño no
  recalcula el layout, así que un sprite animado sale barato.

- Lo que cae fuera de la imagen queda vacío. Las celdas vecinas nunca se cuelan, a ninguna escala.

## Marcos

`border-image` corta una imagen en nueve: las esquinas mantienen su forma, los lados y el centro se
estiran. Un dibujo pequeño sirve de marco para cualquier tamaño.

```css
.panel {
  border-image: url("./art/frame.png") 16 fill / 12px;
}
```

- Los cortes son píxeles de la imagen (sin unidad) o `%`. `fill` dibuja también el centro.
- El ancho después de `/` es una longitud, un número que multiplica el ancho del borde, o `auto`
  para el tamaño del corte. No ocupa lugar en el layout: para eso está `padding`.
- La ruta es relativa a la hoja de estilos, como en un `import`. `url("/frames/panel.png")` es un
  archivo de `public/` y `url("host:frame")` una imagen del host.
- El marco reemplaza al borde, encima de `background-color`. `border-radius` no lo recorta.
- Los lados se estiran. `repeat`, `round`, `space` y `border-image-outset` todavía no están.

## Tinte

CSS no tiene una propiedad que multiplique una imagen por un color, así que esta lleva el prefijo
de Orion:

```css
.gold .icon {
  -orion-tint: #ffd25e;
}
```

El blanco deja la imagen como está; un dibujo en blanco y grises toma cualquier color. Se aplica a
un `<img>` y al marco de `border-image`, no se hereda, y `transition` puede animarlo.

`apps/gallery` (React) y `apps/gallery-vue` usan las tres cosas juntas.

## Dibujo

Los elementos de imagen llegan con el resto de la lista de dibujo, en orden de pintado, cada uno con
el trozo de la imagen que hay que dibujar (`source`, en sus píxeles) y el color que la multiplica.
Un marco son hasta nueve elementos. Las
imágenes nuevas llegan una sola vez cada una por `take_image_uploads` (`orion_take_image_uploads`),
premultiplicadas, como las máscaras de glifos. El renderer de GPU las guarda en un atlas; el host
de ejemplo en C++ las muestrea con el recorte redondeado.

## En la vista previa

La vista previa en canvas pide las imágenes del bundle al servidor de desarrollo y muestra un
cuadrado plano de 64 px para los nombres `host:`. El modo DOM usa un `<img>` real y los
`object-view-box` (solo en Chromium) y `border-image` del navegador; el tinte lo muestra con un
filtro SVG, sin su transición. Con `image-rendering: pixelated` los dos modos se ven igual en tamaños enteros; en los
demás, el navegador toma el píxel más cercano, sin mezclar los de un borde.

## Imágenes de píxeles

Una imagen pequeña dibujada más grande sale borrosa. `image-rendering` conserva sus píxeles, como en
un navegador:

```css
.icon {
  width: 96px;
  image-rendering: pixelated;
}
```

- `auto`, el valor por defecto, suaviza. `pixelated` dibuja cada píxel de la imagen como un cuadrado
  liso. Si el tamaño no es un múltiplo entero, solo el píxel de pantalla que cruza un borde mezcla
  dos de ellos, así que nada tiembla al moverse.
- Se hereda, de modo que una regla puede cubrir una pantalla, y vale para `<img>` y `border-image`.
- Un host que dibuja la lista lee `pixelated` en el elemento de imagen; uno que solo sabe suavizar
  puede ignorarlo. En ambos casos debe tomar sus muestras medio píxel por dentro de `source`, o se
  ve una línea del vecino en el borde de un trozo.

## Todavía no

Otros formatos, `object-fit`, marcos
que repiten sus lados y fuentes bitmap.
