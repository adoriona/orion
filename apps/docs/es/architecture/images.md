# Imágenes

`<img src>` muestra una imagen. Puede venir del bundle de la UI o del host.

## Desde el bundle

```tsx
import potion from "./icons/potion.png";

<img className="icon" src={potion} />;
```

- Solo PNG. Vite incrusta los imports como URLs `data:image/png;base64`; los archivos de la
  carpeta `public/` de la UI se copian tal cual al bundle y se usan por ruta
  (`src="/icons/sword.png"`).
- Las rutas son relativas a la carpeta del bundle y no pueden salir de ella. Un archivo que falta o
  está roto se avisa una sola vez en el log y el elemento no ocupa espacio.
- El tamaño de la imagen es el tamaño intrínseco del elemento. Si en el CSS solo se fija `width` o
  `height`, el otro lado mantiene la proporción de la imagen. El padding y `border-radius` se
  aplican.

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

`Ui::missing_images()` lista los valores de `src` que todavía no tienen imagen, para que un host
pueda cargarlos cuando hagan falta.

## Dibujo

Los elementos de imagen llegan con el resto de la lista de dibujo, en orden de pintado. Las
imágenes nuevas llegan una sola vez cada una por `take_image_uploads` (`orion_take_image_uploads`),
premultiplicadas, como las máscaras de glifos. El renderer de GPU las guarda en un atlas; el host
de ejemplo en C++ las muestrea con el recorte redondeado.

## En la vista previa

La vista previa en canvas pide las imágenes del bundle al servidor de desarrollo y muestra un
cuadrado plano de 64 px para los nombres `host:`. El modo DOM usa un `<img>` real.

## Todavía no

Otros formatos, celdas de hojas de sprites (`object-view-box`), `image-rendering: pixelated` (la
GPU filtra de forma lineal), paneles de nueve cortes y fuentes bitmap.
