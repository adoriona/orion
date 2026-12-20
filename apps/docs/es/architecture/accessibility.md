# Accesibilidad

Orion dibuja sus propios píxeles, así que un lector de pantalla no puede leer la UI desde la
ventana. En su lugar el núcleo la describe, y el host pasa esa descripción a la API de
accesibilidad de la plataforma.

## El árbol

`Ui::accessibility_tree()` (o `accessibility_json()`, `orion_accessibility_json` en C) lista lo que
anuncia un lector de pantalla, en el orden del documento:

```json
[
  {
    "id": 35,
    "parent": null,
    "role": "switch",
    "name": "Music",
    "bounds": [570, 291, 56, 30],
    "focusable": true,
    "focused": false,
    "disabled": false,
    "states": [["checked", "true"]]
  }
]
```

| Campo                              | Viene de                                                                                                                                            |
| ---------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------- |
| `role`                             | `role`, o la etiqueta (`button`, `input` como `textbox`, `img`, `a` como `link`, `ul`, `li`, `h1`..`h6`...); `text` para elementos con texto propio |
| `name`                             | `aria-label`, `aria-labelledby` (ids), `alt`, el texto de botones, enlaces, encabezados e interruptores, `title`, `placeholder`                     |
| `value`                            | el valor de un campo, `aria-valuetext` o `aria-valuenow`                                                                                            |
| `range`                            | `aria-valuemin` y `aria-valuemax`                                                                                                                   |
| `level`                            | `aria-level`, o la etiqueta del encabezado                                                                                                          |
| `bounds`                           | la caja del elemento en píxeles lógicos (por la escala del viewport para los físicos)                                                               |
| `focusable`, `focused`, `disabled` | el modelo de foco                                                                                                                                   |
| `states`                           | `aria-checked`, `aria-pressed`, `aria-selected`, `aria-expanded`, tal como se escribieron                                                           |

`parent` es el ancestro listado más cercano. Los elementos con `display: none` o
`aria-hidden="true"` se dejan fuera junto con sus hijos, igual que los hijos de botones,
interruptores, deslizadores y otros controles que un lector de pantalla lee como una sola cosa.

Escribe la UI con el mismo ARIA que en la web. El ejemplo de ajustes etiqueta cada control con
`aria-labelledby` apuntando a la etiqueta de su fila, usa `role="switch"` con `aria-checked` para
los interruptores y `role="meter"` para el volumen. Los adaptadores de React, Vue y Solid escriben
los booleanos de `aria-*` como `"true"` y `"false"`, como sus renderers de navegador.

## Hosts

Un host construye el árbol de la plataforma a partir del JSON (AccessKit, UI Automation, AT-SPI,
los nodos de accesibilidad de Android) y lo refresca después de `update`. Los cambios en un `alert`
u otra región viva se anuncian comparando dos árboles. Orion todavía no trae ningún puente. El demo
escribe el árbol con `--accessibility FILE`.

En la vista previa del navegador, el modo DOM lo lee el soporte de lector de pantalla del propio
navegador; el modo canvas no tiene camino para un lector de pantalla.

## Tamaño del texto

`Ui::set_text_scale(scale)` (`orion_set_text_scale`) multiplica todos los tamaños de fuente, de 0.5
a 3. Los tamaños en `em` crecen con el texto y los tamaños en `px` se quedan, como el zoom solo de
texto de un navegador, así que dimensiona en `em` las cajas que contienen texto. El demo acepta
`--text-scale 1.5`.

## Movimiento

Ver [movimiento reducido](./animations#movimiento-reducido).
