# Texto

El núcleo hace su propio layout de texto, así que una UI se ve igual en el runtime nativo y en
la vista previa WASM. Cada nodo de texto pasa por cinco pasos:

1. **Espacios**: las secuencias de espacios y saltos de línea se reducen a un espacio, salvo que
   `white-space` los conserve.
2. **Bidi**: el algoritmo bidireccional de Unicode resuelve los niveles. La dirección del
   párrafo viene de la propiedad CSS `direction`.
3. **Segmentación y fallback**: el texto se divide en tramos por dirección y fuente. Cada
   carácter usa la primera fuente de la cadena de su estilo que lo cubre (ver [Fuentes](#fuentes)); los espacios, las marcas
   combinantes y los joiners se quedan con la fuente del tramo, para que una marca nunca caiga
   en otra fuente que su letra base.
4. **Shaping**: HarfRust da forma a cada tramo (formas de unión del árabe, marcas del tailandés,
   kerning, ligaduras). Los planes de shaping se cachean por fuente, dirección y escritura.
5. **Cortes de línea**: ICU4X encuentra los puntos de corte, incluido el tailandés, lao, jemer y
   birmano sin espacios gracias a su modelo LSTM, y las líneas se llenan hasta el ancho de la
   caja. Después cada línea se coloca en orden visual.

Los layouts terminados se cachean por texto, fuente, tamaño, alto de línea, ancho y dirección, así que
medir el mismo texto dos veces durante el layout cuesta una búsqueda. Un texto que cabe en una
línea pasa por el shaping una vez, pregunte el layout por los anchos que pregunte, y un texto nuevo
que mide lo mismo que el anterior no toca el resto del layout. Cada glifo se rasteriza una
sola vez por fuente, glifo y tamaño en el atlas.

`text-align` acepta `start` y `end`, que siguen a `direction`, además de `left`, `center` y
`right`. Las filas flex se invierten dentro de un contenedor de derecha a izquierda, como en un
navegador.

## Fuentes

Una UI dibuja solo con las fuentes que lleva su bundle, nunca con las del ordenador. El plugin de
Vite las lista, y toma la familia y el peso de cada una del propio archivo:

```ts
orion({
  fonts: [
    "fonts/NotoSans-Regular.ttf", // "Noto Sans", 400
    "fonts/NotoSans-Bold.ttf", // "Noto Sans", 700
    { file: "fonts/Signs.otf", family: "Titles", weight: 900 }, // con nombre puesto aquí
    "fonts/NotoSansArabic-Regular.ttf",
  ],
});
```

El CSS las pide con `font-family` y `font-weight`, y las dos se heredan:

```css
.title {
  font-family: Titles, "Noto Sans";
  font-weight: 900;
}
```

Para cada carácter el núcleo prueba las familias que nombra el estilo, en orden, y después las demás
familias del bundle en el orden de la lista, así que la primera es la predeterminada. De cada
familia usa el archivo con el peso más cercano, elegido como en CSS. Un texto árabe en negrita, con
el bundle de arriba, se dibuja con la fuente árabe normal: un peso que falta nunca se imita
engordando las letras, tampoco en la vista previa.

El build comprueba las dos propiedades. Una familia que el bundle no tiene, o un peso sin archivo en
la familia de la regla (en ninguna, si la regla no nombra familia), es un error:

```
src/style.css:12:3: font-weight: 600 has no font file; "Noto Sans" has 400, 700
```

`normal` es 400 y `bold` es 700. `bolder`, `lighter` y los nombres genéricos (`sans-serif`,
`monospace`) no están soportados, porque no hay fuentes del sistema a las que ir. Las fuentes son
archivos TrueType u OpenType (`.ttf`, `.otf`), con un peso cada uno; una fuente variable se usa en
su peso por defecto. Un host que monta su propio `Ui` pone los nombres con
`Ui::add_font_face(bytes, family, weight)`.

`apps/menu` incluye una fuente latina, una árabe y una tailandesa y cambia entre los tres idiomas en
tiempo de ejecución.

## Todavía no

Cursivas (`font-style`), texto vertical, guiones de corte, emoji a color y `text-overflow`.
