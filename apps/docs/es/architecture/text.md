# Texto

El núcleo hace su propio layout de texto, así que una UI se ve igual en el runtime nativo y en
la vista previa WASM. Cada nodo de texto pasa por cinco pasos:

1. **Espacios**: las secuencias de espacios y saltos de línea se reducen a un espacio.
2. **Bidi**: el algoritmo bidireccional de Unicode resuelve los niveles. La dirección del
   párrafo viene de la propiedad CSS `direction`.
3. **Segmentación y fallback**: el texto se divide en tramos por dirección y fuente. Cada
   carácter usa la primera fuente de la lista del bundle que lo cubre; los espacios, las marcas
   combinantes y los joiners se quedan con la fuente del tramo, para que una marca nunca caiga
   en otra fuente que su letra base.
4. **Shaping**: HarfRust da forma a cada tramo (formas de unión del árabe, marcas del tailandés,
   kerning, ligaduras). Los planes de shaping se cachean por fuente, dirección y escritura.
5. **Cortes de línea**: ICU4X encuentra los puntos de corte, incluido el tailandés, lao, jemer y
   birmano sin espacios gracias a su modelo LSTM, y las líneas se llenan hasta el ancho de la
   caja. Después cada línea se coloca en orden visual.

Los layouts terminados se cachean por texto, tamaño, alto de línea, ancho y dirección, así que
medir el mismo texto dos veces durante el layout cuesta una búsqueda. Un texto que cabe en una
línea pasa por el shaping una vez, pregunte el layout por los anchos que pregunte, y un texto nuevo
que mide lo mismo que el anterior no toca el resto del layout. Cada glifo se rasteriza una
sola vez por fuente, glifo y tamaño en el atlas.

`text-align` acepta `start` y `end`, que siguen a `direction`, además de `left`, `center` y
`right`. Las filas flex se invierten dentro de un contenedor de derecha a izquierda, como en un
navegador.

## Fuentes

`orion({ fonts: [...] })` lista las fuentes del bundle. La primera es la predeterminada y las
demás son la cadena de fallback, en orden. `apps/menu` incluye una fuente latina, una árabe y una
tailandesa y cambia entre los tres idiomas en tiempo de ejecución.

## Todavía no

Familias, pesos y estilos de fuente (`font-family`, `font-weight`), texto vertical, guiones de
corte, emoji a color y `text-overflow`.
