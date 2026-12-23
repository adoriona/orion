# Entrada y foco

Una UI de juego tiene que funcionar con mando, teclado, ratón y pantalla táctil, muchas veces en la
misma pantalla. El núcleo recibe los cuatro y los convierte en los eventos DOM que la UI ya
escucha (`click`, `focus`, `blur`, `input`, `change`, `cancel`), así que un componente escrito para
el ratón también funciona con un mando. Cómo se mueve el foco lo fija el
[ADR 0010](../adr/0010-spatial-focus-model).

## Acciones

Los hosts asignan sus botones y teclas a ocho acciones y llaman a `Ui::action` (`orion_action` en
C):

| Acción     | Teclas y botones por defecto        | Efecto                                                              |
| ---------- | ----------------------------------- | ------------------------------------------------------------------- |
| `up`       | flecha arriba, cruceta arriba       | enfoca el elemento enfocable más cercano por encima                 |
| `down`     | flecha abajo, cruceta abajo         | ... por debajo                                                      |
| `left`     | flecha izquierda, cruceta izquierda | ... a la izquierda                                                  |
| `right`    | flecha derecha, cruceta derecha     | ... a la derecha                                                    |
| `next`     | Tab, gatillo derecho                | el siguiente elemento en el orden del documento (da la vuelta)      |
| `previous` | Shift+Tab, gatillo izquierdo        | el elemento anterior en el orden del documento (da la vuelta)       |
| `activate` | Enter, Espacio, botón sur (A)       | un `click` sobre el elemento enfocado                               |
| `cancel`   | Escape, botón este (B)              | un evento `cancel` sobre el elemento enfocado (o la raíz), que sube |

Si nada tiene el foco, la primera acción enfoca el elemento con `autofocus` o, si no hay, el
primero enfocable. Enfocable significa `button`, `input`, `select`, `textarea`, `a` o cualquier
cosa con `tabindex="0"` o mayor, que no esté `disabled` ni dentro de `display: none`. Un elemento
recién enfocado se desplaza hasta quedar a la vista dentro de sus contenedores con scroll: si ya se
ve no mueve nada, y si no, queda en el centro.

El foco que viene de una acción activa `:focus-visible`; una pulsación del ratón activa solo
`:focus`, como en un navegador. Da estilo al resalte del mando con `:focus-visible` y a los dos
con `:focus`. `:focus-within` coincide con los ancestros del elemento enfocado.

Las flechas paran en el último elemento de esa dirección. Con `data-focus-wrap="vertical"`,
`"horizontal"` o `"both"` en un contenedor dan la vuelta dentro de él: hacia abajo desde la última fila
se llega a la primera, y hacia la derecha desde el final de una fila a su principio. En el eje que da
la vuelta, las flechas no salen del contenedor.

```tsx
<div className="menu" data-focus-wrap="vertical">
```

`Ui::action` devuelve los eventos que causó, y `UiRuntime::action` (`taken` en C) si la UI usó el paso:
el foco se movió, o alguien escuchó el `click` o el `cancel`. Si no lo usó, el paso es del host: puede
pasar a otra ventana, o cerrar esta con un cancel.

La UI también puede mover el foco: `element.focus()` y `blur()` en `@adoriona/orion-dom`, y
`autoFocus` en React.

## Mandos en los hosts

- El demo nativo lee los mandos con gilrs (necesita libudev en Linux): cruceta y stick izquierdo
  para las flechas, A para activar, B para cancelar y los gatillos para siguiente y anterior.
- La vista previa lee solo el teclado.
- Los hosts de ejemplo y cualquier otro host asignan su propia entrada a `orion_action`.

## Compartir el puntero con el juego

Una ventana puede abrirse con el ratón ya dentro. `pointer_rest` dice dónde está, así que lo que tiene
debajo toma su estilo de `:hover`, mientras que `onPointerEnter` espera a que se mueva de verdad a otra cosa.

Las llamadas del puntero (`pointer_move`, `pointer_down`, `pointer_up` y `touch_start`) devuelven si el
puntero está sobre algo de la UI, `over` en C. Cuando no lo está, el clic es del juego que hay detrás.

Cuenta cualquier elemento dentro de la raíz, se dibuje o no, salvo que su `pointer-events` sea `none`.
Como en CSS, el valor se hereda, así que una página que cubre la pantalla deja pasar el puntero y cada
panel lo recupera:

```css
.page {
  width: 100%;
  height: 100%;
  pointer-events: none;
}
.panel {
  pointer-events: auto;
}
```

Un elemento con `none` también deja que los clics, el hover y los toques lleguen a lo que tiene debajo,
como una insignia encima de un botón.

`:hover` también sigue a una página que se mueve debajo de un puntero quieto: una lista que se
desplaza o una ventana que se abre. Los eventos `pointerenter` y `pointerleave` esperan a que el
puntero se mueva, así que una UI que selecciona lo que el puntero toca conserva hasta entonces la
selección del mando o del teclado:

```tsx
<button onPointerEnter={(event) => event.currentTarget.focus()}>
```

## Táctil

`Ui::touch_start`, `touch_move`, `touch_end` y `touch_cancel` reciben una llamada por dedo (un id
por dedo):

- Un dedo que se levanta a menos de 8 px de donde tocó es un toque: hover, pulsación y `click`,
  como con el ratón.
- Un dedo que se mueve más desplaza el contenedor con scroll que tiene debajo (`overflow: scroll`
  o `auto`) y nunca hace clic.
- Levantar el dedo mientras se mueve inicia un fling que va frenando durante los siguientes
  frames. Un toque nuevo lo detiene. Llama a `advance(dt_ms)` y a `update()` mientras `animating()`
  sea true.

La vista previa envía entrada táctil cuando el navegador informa `pointerType: "touch"`, así que
se puede probar con el modo de dispositivo del navegador.

## Campos de texto

`<input>` es un campo de texto de una sola línea. El núcleo guarda su atributo `value` y un cursor:

- `Ui::text_input(text)` inserta el texto escrito en el cursor (desde el teclado, un IME o un
  teclado en pantalla). Los caracteres de control se descartan.
- `Ui::key(Key)` maneja Backspace, Delete, Left, Right, Home, End y Enter.
- Cada edición lanza `input` con el valor nuevo. Enter, o salir del campo después de una edición,
  lanza `change`, como en un navegador.
- Una pulsación pone el cursor bajo el puntero. Un valor largo se desliza a la izquierda para
  mantener el cursor a la vista.
- `placeholder` se muestra, a media opacidad, mientras el valor está vacío.
- `Ui::text_input_rect()` da la caja del campo enfocado: el host abre ahí su teclado en pantalla o
  coloca su ventana de IME, y envía las teclas de edición al campo en vez de las flechas.

En React, `onChange` y `onInput` reciben los dos el evento `input`, como React DOM, y escribir
`value` actualiza el campo. En C son `orion_text_input`, `orion_key` con `ORION_KEY_*` y
`orion_text_input_rect`.

Todavía no se soporta: selección, portapapeles, texto de composición del IME, campos de contraseña,
varias líneas y un cursor que parpadee. La vista previa en modo canvas lee pulsaciones de teclas,
así que ahí el pegado y el IME no llegan al campo; el modo DOM usa un `<input>` real y tiene los
dos.

## Ejecuciones con guion

El demo puede reproducir entrada sin ventana con `--script` (un paso cada `--step-every` frames):

| Paso               | Significado                                          |
| ------------------ | ---------------------------------------------------- |
| `down`, `activate` | una acción por su nombre                             |
| `tap:CLASS`        | un toque en el centro del primer `.CLASS`            |
| `drag:CLASS:DY`    | un dedo arrastrado `DY` píxeles sobre `.CLASS`       |
| `type:TEXT`        | texto escrito para el campo enfocado                 |
| `key:NAME`         | una tecla de edición por su nombre DOM (`ArrowLeft`) |

`dev.sh scripts` ejecuta cada ejemplo solo con acciones de mando y otra vez solo con táctil, y
además una prueba de escritura en la pantalla de ajustes.
