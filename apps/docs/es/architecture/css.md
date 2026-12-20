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

No soportado: combinadores de hermanos (`+`, `~`), pseudo-elementos (`::before`), `:has()` y
reglas anidadas. Los selectores de atributo y `:focus`, `:focus-visible`, `:disabled`,
`:checked`, `:nth-child` y `:not` están previstos, pero todavía no.

## Propiedades

| Grupo              | Propiedades                                                                                                                                                                      |
| ------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Display y posición | `display` (`flex`, `block`, `none`), `position` (`relative`, `absolute`; `static` se trata como `relative`), `top`, `right`, `bottom`, `left`, `inset`                           |
| Flexbox            | `flex-direction`, `flex-wrap`, `justify-content`, `align-content`, `align-items`, `align-self`, `flex`, `flex-grow`, `flex-shrink`, `flex-basis`, `gap`, `row-gap`, `column-gap` |
| Modelo de caja     | `width`, `height`, `min-*` y `max-*`, `margin` y sus lados, `padding` y sus lados                                                                                                |
| Bordes             | `border`, `border-width` (de 1 a 4 valores), `border-color`, `border-style` (`solid`, `none`), `border-radius` (un valor)                                                        |
| Color y efectos    | `color`, `background-color`, `background` (un solo color), `opacity`                                                                                                             |
| Texto              | `font-size`, `line-height`, `text-align`                                                                                                                                         |

## Valores

- Longitudes: `px`, `%`, `em`, `rem` (16 px) y `0`. `auto` donde CSS lo permite.
- Colores: `#rgb`, `#rgba`, `#rrggbb`, `#rrggbbaa`, `rgb()`, `rgba()` y los nombres
  `transparent`, `black`, `white`, `red`, `green`, `blue`, `yellow`, `orange`, `purple`, `gray`
  y `grey`.
- Números para `flex-grow`, `flex-shrink`, `opacity` y `line-height` sin unidad.

## Errores

Hay tres tipos:

- **Fuera del subconjunto**, con la alternativa: `float`, `clear`, layout en columnas,
  `border-image`, `filter` y `backdrop-filter`, unidades físicas como `cm` o `pt`, bordes
  punteados o discontinuos, `!important`.
- **Previsto, todavía no implementado**: por ejemplo `display: grid`, `overflow`, `z-index`,
  `transform`, `transition`, `animation`, `box-shadow`, `font-family`, `font-weight`, `vw` y
  `vh`, `var()` y `calc()`, at-rules como `@media`, bordes por lado y radio por esquina.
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

Las props `style` en línea tampoco están soportadas; el adaptador de React avisa una vez y las
ignora. Usa clases.
