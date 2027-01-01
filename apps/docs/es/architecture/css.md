# Subconjunto de CSS

Orion no interpreta CSS en tiempo de ejecución. `@adoriona/orion-vite` compila cada hoja de
estilos a una tabla tipada al construir la UI (ver
[ADR 0004](../adr/0004-styles-compiled-at-build-time)). Ese mismo paso es el lint: lo que el
núcleo no sabe dibujar es un error de build con su línea y columna. Nada se descarta en silencio.

## Selectores

| Soportado                                          | Ejemplo                           |
| -------------------------------------------------- | --------------------------------- |
| Etiqueta, clase, id, universal                     | `button`, `.panel`, `#hud`, `*`   |
| Compuestos                                         | `button.primary`                  |
| Combinadores de descendiente e hijo                | `.panel .title`, `.row > .button` |
| Listas de selectores                               | `.a, .b`                          |
| `:root` (el nodo raíz de Orion)                    | `:root`                           |
| `:hover`, `:active`, `:first-child`, `:last-child` | `.button:hover`                   |
| `:focus`, `:focus-visible`, `:focus-within`        | `.button:focus-visible`           |
| `:disabled`                                        | `button:disabled`                 |

No soportado: combinadores de hermanos (`+`, `~`), pseudo-elementos (`::before`), `:has()` y
reglas anidadas. Los selectores de atributo, `:checked`, `:nth-child` y `:not` están previstos,
pero todavía no. Mira [Entrada y foco](./input) para saber cuándo se aplica `:focus-visible`.

## Propiedades

| Grupo              | Propiedades                                                                                                                                                                                                                                                               |
| ------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Display y posición | `display` (`flex`, `grid`, `block`, `none`), `position` (`relative`, `absolute`; `static` se trata como `relative`), `top`, `right`, `bottom`, `left`, `inset`, `z-index`                                                                                                 |
| Flexbox            | `flex-direction`, `flex-wrap`, `justify-content`, `align-content`, `align-items`, `align-self`, `flex`, `flex-grow`, `flex-shrink`, `flex-basis`, `gap`, `row-gap`, `column-gap`                                                                                          |
| Grid               | `grid-template-columns`, `grid-template-rows`, `grid-auto-columns`, `grid-auto-rows`, `grid-auto-flow`, `grid-column`, `grid-row` y sus `-start` y `-end`, `grid-area` (líneas), `justify-items`, `justify-self`, `place-content`, `place-items`, `place-self`            |
| Modelo de caja     | `width`, `height`, `min-*` y `max-*`, `margin` y sus lados, `padding` y sus lados                                                                                                                                                                                         |
| Bordes             | `border`, `border-top`, `border-right`, `border-bottom`, `border-left` y el `-width`, `-color` y `-style` (`solid`, `none`) de todos o de un lado, `border-radius` (un valor)                                                                                             |
| Color y efectos    | `color`, `background-color`, `background` (un solo color), `opacity`                                                                                                                                                                                                      |
| Imágenes           | `object-view-box`, `border-image` (`-source`, `-slice`, `-width`, `-repeat`), `-orion-tint`, `image-rendering` (`auto`, `pixelated`); ver [Imágenes](./images)                                                                                                            |
| Texto              | `font-size`, `font-family`, `font-weight`, `line-height`, `letter-spacing`, `text-align` (`start`, `end`, `left`, `center`, `right`), `direction` (`ltr`, `rtl`), `white-space` (`normal`, `nowrap`, `pre`, `pre-wrap`, `pre-line`), `text-overflow` (`clip`, `ellipsis`) |
| Desbordamiento     | `overflow`, `overflow-x`, `overflow-y` (`visible`, `hidden`, `clip`, `scroll`, `auto`); `scroll` y `auto` recortan y se desplazan con la rueda, sin barras                                                                                                                |
| Movimiento         | `transition` y sus longhands, `animation` y sus longhands, `@keyframes`, `transform` (funciones translate, scale y rotate), `transform-origin`; ver [Animaciones](./animations)                                                                                           |
| Puntero            | `pointer-events` (`auto`, `none`); ver [Entrada y foco](./input#compartir-el-puntero-con-el-juego)                                                                                                                                                                        |

### Grid

Las pistas aceptan longitudes, porcentajes, `fr`, `auto`, `min-content`, `max-content`, `minmax()`,
`fit-content()` y `repeat()`, con un número, `auto-fill` o `auto-fit`. Un elemento se coloca por
número de línea, contado desde el final cuando es negativo, o con `span 2`. Las líneas y las áreas no
tienen nombre.

```css
.bag {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(72px, 1fr));
  gap: 8px;
}

.bag .wide {
  grid-column: span 2;
}
```

### Capas

Toda caja cuenta como posicionada, así que `z-index` sirve en cualquiera, y las del mismo nivel se
apilan en el orden del árbol. Como en CSS, `z-index`, una `opacity` menor que 1 y un `transform`
encierran las capas de lo que tienen dentro. El puntero encuentra la caja que está encima. Una caja
elevada se sigue recortando con el ancestro que oculta su desbordamiento.

### Texto que no cabe

`text-overflow: ellipsis` funciona en un elemento que solo tiene texto, con `display: block` y un
`overflow` distinto de `visible`. Un tabulador en `pre` o `pre-wrap` mide siempre ocho espacios.

## Versiones del contrato

El subconjunto tiene versión. Cada build escribe en `orion.json` el contrato con el que se
compiló (`"contract": 1`), y un runtime rechaza una UI que pida un contrato más nuevo que el que
soporta. Una UI que también deba correr en un runtime viejo fija la versión en el plugin de
Vite, y entonces las propiedades agregadas después de esa versión son errores de lint:

```ts
orion({ contract: 0 });
// overflow-y needs CSS contract 1; this UI pins contract 0
```

| Versión | Fase | Agrega                                                                                                                                                                                                                                                                             |
| ------- | ---- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 0       | O0   | Selectores, flexbox, modelo de caja, bordes, colores, `font-size`, `line-height`, `text-align`                                                                                                                                                                                     |
| 1       | O2   | `direction`, `text-align: start` y `end`, `overflow`, `overflow-x`, `overflow-y`                                                                                                                                                                                                   |
| 2       | O4   | `transition` y sus propiedades sueltas, `transform`, `:focus`, `:focus-visible`, `:focus-within`, `:disabled`                                                                                                                                                                      |
| 3       | O5   | `font-family`, `font-weight`                                                                                                                                                                                                                                                       |
| 4       | O5   | `object-view-box`, `border-image` y sus longhands, `-orion-tint`, grid, `z-index`, un borde por lado, `white-space`, `letter-spacing`, `text-overflow`, `pointer-events`, `image-rendering`, `scale()` y `rotate()`, `transform-origin`, `animation` y sus longhands, `@keyframes` |

## Valores

- Longitudes: `px`, `%`, `em`, `rem` (16 px) y `0`. `auto` donde CSS lo permite.
- Colores: `#rgb`, `#rgba`, `#rrggbb`, `#rrggbbaa`, `rgb()`, `rgba()` y los nombres
  `transparent`, `black`, `white`, `red`, `green`, `blue`, `yellow`, `orange`, `purple`, `gray`
  y `grey`.
- Imágenes: `url()` con una ruta, una URL `data:` o un nombre `host:`.
- Números para `flex-grow`, `flex-shrink`, `opacity` y `line-height` sin unidad.

## Errores

Hay tres tipos:

- **Fuera del subconjunto**, con la alternativa: `float`, `clear`, layout en columnas,
  `filter` y `backdrop-filter`, unidades físicas como `cm` o `pt`, bordes
  punteados o discontinuos, `!important`.
- **Previsto, todavía no implementado**: por ejemplo `box-shadow`, `vw` y
  `vh`, `var()` y `calc()`, at-rules como `@media`, áreas de grid con nombre y
  radio por esquina.
- Propiedades **desconocidas** y valores mal escritos.

Con este archivo:

```css
.a {
  color: red;
  float: left;
}
```

el build se detiene con:

```
Orion CSS lint failed:
src/style.css:3:3: float is not supported; use display: flex
```

Se listan todos los errores del archivo, uno por línea, como `archivo:línea:columna: mensaje`.
Los mensajes están en inglés. El mismo texto aparece en la terminal y en el panel de errores de la
[vista previa](./preview).

Los errores se tratan de una de tres formas:

| Cuándo                               | Qué pasa                                                                                                                               |
| ------------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------- |
| `vite build`                         | El build falla                                                                                                                         |
| `vite` (la vista previa)             | Se aplican las reglas válidas; los errores van a la terminal y al panel de errores                                                     |
| `ORION_CSS_ERRORS=report vite build` | Se aplican las reglas válidas; los errores van a `diagnostics` en `orion.json`, y el visor nativo los imprime y los dibuja en un panel |

Las dos últimas permiten comparar una hoja rota en el navegador y en el host: los dos dibujan las
mismas reglas y muestran las mismas líneas.

## Una hoja como tabla

Una hoja importada se aplica en cuanto arranca la UI. Con `?table` el import solo da su tabla, y
`setStyleSheet` la aplica con un nombre. Una hoja que toma un nombre ya usado reemplaza a la anterior
y conserva su lugar en el orden, así que una UI puede cambiar todo su aspecto mientras corre:

```ts
import { setStyleSheet } from "@adoriona/orion-dom";
import dark from "./dark.css?table";
import light from "./light.css?table";

const wear = (look: "dark" | "light") => setStyleSheet("look", look === "dark" ? dark : light);
```

Dos aspectos que solo cambian en unos valores pueden compartir una hoja. La opción `rewriteCss` del
plugin recibe el código, el archivo y la consulta del import, y devuelve lo que se compila, así que
`$ink` puede ser un color en `./app.css?table&look=dark` y otro sin ella.

## Estilos en línea

Un valor que la pantalla calcula mientras corre, como cuánto se llena una barra o dónde va una
marca, va en el estilo propio del elemento. En los cuatro adaptadores es la prop `style`:

```tsx
<div className="fill" style={{ width: `${percent}%` }} />
<div className="marker" style={{ transform: `translate(${x}px, ${y}px)`, opacity: 0.8 }} />
```

El código que tiene el elemento, por ejemplo con un `ref`, puede escribir ese mismo estilo sin
renderizar. Es la forma más barata de mover algo en cada frame:

```tsx
marker.current.style.transform = `translate(${x}px, ${y}px)`;
```

Con muchos elementos a la vez, `setTransform` recibe los mismos pasos en números (píxeles, grados y
factores), así que no se escribe ni se lee ningún texto. Siempre escribe: llámalo cuando algo se haya
movido.

```tsx
marker.current.style.setTransform(["translate", x, y], ["rotate", 45], ["scale", 1.2, 1.2]);
```

- **Posición**: `top`, `right`, `bottom`, `left`.
- **Tamaño**: `width`, `height` y sus formas `min-` y `max-`.
- **`font-size`** y **`z-index`**, con las mismas reglas que en una hoja de estilos.
- **`opacity`**, **`transform`**, **`transform-origin`** y **`object-view-box`**.
- Los nombres van en `camelCase` o con guiones. Un número es una longitud en píxeles (o la
  opacidad o la capa); el texto acepta `px`, `%`, `em` y `rem`, y `auto` donde CSS lo acepta.
- `null`, `undefined`, `false` y `""` quitan el valor, y vuelven a decidir las hojas de estilo.
- El estilo propio gana a todas las reglas, y `transition` también se le aplica.

Lo demás va en una clase, donde el lint lo ve. Otra propiedad, o un valor que no se entiende, avisa
una vez en el log y deja el estilo como estaba. Un cambio solo de `opacity` y `transform`
[se salta el layout](./benchmarks#un-frame-con-un-cambio). Los estilos en línea llegaron con el
contrato 3.
