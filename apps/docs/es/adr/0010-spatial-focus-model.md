# 0010. Modelo de foco espacial

- **Estado:** Aceptada
- **Fecha:** 2026-12-20

## Contexto

Las pantallas de juego se usan más con mando que con ratón. Los navegadores mueven el foco solo con
Tab en el orden del documento, y cada motor de juego inventa su propia navegación direccional, casi
siempre con listas de vecinos escritas a mano en cada pantalla. Orion necesita un solo modelo que
funcione en cualquier pantalla sin marcado extra y que un desarrollador web ya entienda.

## Decisión

- El foco vive en el núcleo, no en el JS de la UI. Los hosts envían ocho acciones (`up`, `down`,
  `left`, `right`, `next`, `previous`, `activate`, `cancel`); el núcleo mueve el foco y lanza los
  eventos DOM.
- Enfocable es la regla del navegador: etiquetas interactivas o `tabindex >= 0`, que no estén
  deshabilitadas y estén renderizadas.
- Las flechas eligen el elemento enfocable más cercano por delante en esa dirección según la
  geometría de las cajas: los candidatos cuya caja se solapa con la actual a lo largo de la
  dirección ganan a los demás; después cuenta la menor distancia, más una penalización si no hay
  solape, más un peso pequeño por desalineación. Sin listas de vecinos.
- `next` y `previous` recorren el orden del documento y dan la vuelta, como Tab.
- `activate` es un `click` y `cancel` un evento `cancel` que sube, así que el código pensado para
  el ratón funciona con un mando.
- El foco por acción activa `:focus-visible` y el foco por puntero solo `:focus`, como en los
  navegadores.
- Los campos de texto se quedan con las flechas para el cursor mientras tienen el foco; los hosts
  consultan `text_input_rect`.

## Consecuencias

- Todos los ejemplos funcionan solo con mando, sin código por pantalla; `dev.sh scripts` lo
  comprueba.
- Los layouts poco comunes aún pueden sorprender a la geometría; la UI puede mover el foco ella
  misma con `focus()`. Más adelante se pueden añadir pistas explícitas de vecinos (como `nav-up`)
  si las pantallas reales las necesitan.
- El mismo modelo sirve para teclados, mandos de TV y mandos de consola, y la vista previa del
  navegador se comporta igual.
