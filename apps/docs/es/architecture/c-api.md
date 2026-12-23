# API de C

`packages/orion-capi` permite que un host escrito en C, C++ o cualquier lenguaje con FFI de C
ejecute una UI de Orion. El host conserva su ventana, su renderer y su entrada: Orion recibe la
entrada y el estado del host, ejecuta la UI y devuelve una lista de dibujo que el host pinta. El
núcleo no cambia según el host ([ADR 0001](../adr/0001-rust-core-with-c-api)).

- `include/orion.h`: la cabecera de C, generada desde el código Rust con cbindgen y versionada.
  `dev.sh header` la regenera; un test falla si está desactualizada.
- `include/orion.hpp`: un envoltorio de C++17 solo de cabecera (`orion::Runtime`, excepciones,
  RAII).
- El crate genera `liborion_capi.a` y una biblioteca compartida. En Linux, el enlace estático
  necesita además `-lpthread -ldl -lm`.

## Ciclo de vida

```c
OrionConfig config = {0};
config.abi_version = ORION_ABI_VERSION;
config.bundle_dir = "ui/dist";             /* lo que escribió el plugin de Vite */
config.host_schema_json = schema_text;     /* opcional: la API del host */
config.width = 1280; config.height = 720; config.scale = 1;
char error[512];
OrionRuntime *ui = orion_runtime_new(&config, error, sizeof error);
if (!ui) { fprintf(stderr, "%s\n", error); return 1; }
/* ... frames ... */
orion_runtime_free(ui);
```

`abi_version` debe coincidir con la cabecera con la que se compiló el host. Un bundle que pide un
contrato CSS más nuevo u otra versión de la API del host se rechaza aquí, con el motivo en
`error`.

| Versión | Qué cambia para un host                                                                        |
| ------- | ---------------------------------------------------------------------------------------------- |
| 4       | `OrionDrawItem` tiene `pixelated`. La estructura es mayor: compila el host con esta cabecera   |
| 3       | `OrionDrawItem` tiene `source` y `matrix`; las llamadas del puntero y `orion_action` responden |

## Un frame

```c
orion_pointer_move(ui, x, y);              /* entrada desde el último frame */
orion_set_state(ui, "shop.coins", "28");   /* estado del host, en JSON */
bool changed;
orion_update(ui, now_ms, &changed);        /* timers, el lote del puente, layout */
size_t n;
const OrionCommand *cmds = orion_take_commands(ui, &n);
for (size_t i = 0; i < n; i++) orion_reply(ui, cmds[i].id, handle(&cmds[i]), NULL);
const OrionGlyphUpload *glyphs = orion_take_glyph_uploads(ui, &n);  /* máscaras nuevas */
uint32_t w, h;
const OrionDrawItem *items = orion_display_list(ui, &n, &w, &h);
```

Las funciones devuelven `OrionStatus`. Con `ORION_STATUS_ERROR`, `orion_last_error` trae el
mensaje. Los punteros que devuelve la API valen hasta la siguiente llamada a la misma función (o a
`orion_update`, para la lista de dibujo); copia lo que deba vivir más.

## Cuando algo sale mal

| Estado                          | Significado                                                     | El runtime después         |
| ------------------------------- | --------------------------------------------------------------- | -------------------------- |
| `ORION_STATUS_ERROR`            | falló esta llamada: JSON inválido, un error del código de la UI | sigue funcionando          |
| `ORION_STATUS_INVALID_ARGUMENT` | un runtime nulo, o una acción o tecla desconocida               | sigue funcionando          |
| `ORION_STATUS_LIMIT_EXCEEDED`   | una UI de la comunidad superó su memoria o su tiempo            | detenido: libéralo         |
| `ORION_STATUS_CRASHED`          | un fallo dentro del propio Orion                                | no hace nada más: libéralo |

Un fallo interno nunca se propaga al host ni afecta a otros runtimes. Después de uno:

- toda función que devuelve un estado responde `ORION_STATUS_CRASHED` sin ejecutar nada; las que
  devuelven un puntero o un bool responden nulo, una cuenta de 0 o false;
- `orion_last_error` conserva el mensaje, que conviene registrar;
- `orion_display_list` sigue devolviendo la última lista que entregó, así el host puede dejar el
  último frame en pantalla mientras prepara el siguiente;
- `orion_runtime_free` funciona, y `orion_runtime_new` vuelve a arrancar el mismo bundle. El
  runtime nuevo empieza de cero: envía otra vez el estado del host y sube otra vez sus glifos e
  imágenes.

Si el fallo ocurre en `orion_runtime_new`, devuelve nulo con el mensaje en `error`. Todo esto
necesita una biblioteca compilada con panics que se desenrollan, lo normal en todos los perfiles de
este repositorio; con `panic = "abort"`, un fallo termina el proceso. Un panic de Rust también
escribe una línea en la salida de errores.

## Pintar la lista de dibujo

Los elementos llegan en orden de pintado. Las coordenadas son píxeles físicos, los colores RGBA
entre 0 y 1 tal como están en el CSS, y la mezcla es premultiplicada
(`dst = src + dst * (1 - src.a)`).

| Tipo                    | Campos                                                                     | Cómo se pinta                                                                                                                                                                                                                                                                                                                                                          |
| ----------------------- | -------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `ORION_DRAW_KIND_RECT`  | `rect`, `color`, `radius`, `border_widths`, `border_color`, `border_sides` | caja redondeada; la cobertura sale de su distancia con signo en el centro del píxel, el fondo cubre toda la caja y el borde se pinta encima, en el anillo entre el contorno y `border_widths` hacia dentro (un borde transparente deja ver el fondo, como en CSS). Solo se pintan los lados de `border_sides`: una caja con bordes de dos colores son varios elementos |
| `ORION_DRAW_KIND_GLYPH` | `rect`, `color`, `glyph`                                                   | la máscara de 8 bits subida para `glyph`, estirada sobre `rect` (uno a uno si el texto no está escalado), por `color`                                                                                                                                                                                                                                                  |
| `ORION_DRAW_KIND_IMAGE` | `rect`, `image`, `radius`, `color` (el alfa es la opacidad)                | la imagen subida para `image`, estirada sobre `rect` y recortada a la caja redondeada; para una textura `host:` registrada sin píxeles, la propia textura del host                                                                                                                                                                                                     |

Cada elemento tiene un rectángulo `clip`; los píxeles fuera de él se saltan.

Un elemento con `turned` pertenece a una caja girada, dada la vuelta o estirada de forma desigual. Su
`rect` y su `clip` son como si no lo estuviera, `matrix` lleva un punto de ahí a la pantalla
(`x' = a x + c y + e`, `y' = b x + d y + f`) y `screen_clip` es un segundo recorte, en pantalla. Para
pintarlo, lleva cada píxel hacia atrás con la inversa de `matrix` y aplica la tabla de arriba. Los
bordes rectos necesitan entonces suavizado, menos entre las piezas de un mismo marco, que tienen
`joined`. Un host que no mira estos campos pinta esas cajas rectas y en otro sitio.

El renderer de GPU de
`orion-wgpu` y el pequeño rasterizador por software de `apps/host-cpp` siguen estas reglas y
coinciden con un margen de 1/255 por canal.

Cada máscara de glifo llega una sola vez por `orion_take_glyph_uploads`: guárdalas en un atlas con
la clave `(font, glyph, size)`. Las imágenes llegan igual por `orion_take_image_uploads`, con su
id como clave; ver [Imágenes](./images).

## Entrada

| Función                                                                          | Para                                              |
| -------------------------------------------------------------------------------- | ------------------------------------------------- |
| `orion_pointer_move`, `orion_pointer_down`, `orion_pointer_up`, `orion_scroll`   | el ratón                                          |
| `orion_pointer_rest`                                                             | dónde está el ratón antes de moverse              |
| `orion_action` con `ORION_ACTION_*`                                              | navegación con mando y teclado                    |
| `orion_touch_start`, `orion_touch_move`, `orion_touch_end`, `orion_touch_cancel` | una llamada por dedo                              |
| `orion_text_input`, `orion_key` con `ORION_KEY_*`, `orion_text_input_rect`       | campos de texto y teclado en pantalla             |
| `orion_animating`, `orion_set_reduced_motion`                                    | transiciones, animaciones y flings                |
| `orion_set_image`                                                                | imágenes para `<img>`, incluidas texturas `host:` |
| `orion_accessibility_json`, `orion_set_text_scale`                               | lectores de pantalla y tamaño del texto           |

Ver [Entrada y foco](./input), [Animaciones](./animations) y [Accesibilidad](./accessibility).
`ORION_ABI_VERSION` es 4. Desde la 3, los elementos de dibujo llevan el trozo de la imagen que hay que dibujar
(`source`), su tinte (`color`) y el sitio de una caja girada (`matrix`), y las llamadas del puntero y
`orion_action` responden.

Las llamadas del puntero reciben un `bool *over` y `orion_action` un `bool *taken`, que pueden ser
nulos: si el puntero está sobre la UI y si la UI usó el paso. Mira
[Compartir el puntero con el juego](./input#compartir-el-puntero-con-el-juego).

## Puente con el host

Es el mismo puente que en Rust ([Puente con el host](./host-bridge)): `orion_set_state` y
`orion_emit` reciben JSON, los comandos llegan con argumentos en JSON y se responden con
`orion_reply` (un resultado en JSON o un texto de error). Los valores se validan contra el esquema.

## UIs de la comunidad

`config.community = true` ejecuta el bundle como código no confiable: límites de memoria y de
tiempo por llamada (`memory_limit`, `time_limit_ms`, 0 para los valores por defecto) y solo los
permisos que no piden consentimiento. `orion_requested_permissions` dice al host qué pide el
bundle, para que muestre al jugador los que necesitan un sí (`ORION_PERMISSION_COMMAND_GAMEPLAY`) y
luego llame a `orion_grant_permissions`. Una UI que supera un límite se detiene: desde entonces
cada llamada devuelve `ORION_STATUS_LIMIT_EXCEEDED`, y el host libera el runtime y muestra su
propia pantalla. Más en [Puente con el host](./host-bridge#uis-de-la-comunidad).

## C++

```cpp
orion::Config config;
config.bundle_dir = "ui/dist";
config.host_schema_json = schema;
orion::Runtime ui(config);                 // lanza orion::Error con el motivo
ui.set_state("shop.coins", "40");
ui.update(now_ms);
for (const OrionCommand& c : ui.take_commands()) ui.reply(c.id, handle(c));
for (const OrionDrawItem& item : ui.display_list().items) draw(item);
```

`orion::LimitExceeded` (subclase de `orion::Error`) se lanza cuando se detiene una UI de la
comunidad, y `orion::Crashed` tras un fallo dentro de Orion.

## Hosts de ejemplo

- `apps/host-cpp`: C++17 sobre `orion.hpp`, una tienda con su estado en el lado de C++ y un
  rasterizador por software que escribe PPM. Lo compila `dev.sh hosts` con g++ a secas; incluye un
  `CMakeLists.txt`.
- `apps/host-rust`: la misma sesión en Rust sobre `orion-js`, pintada con `orion-wgpu`.

Los dos cargan `apps/shop`, una UI con su propio esquema, y ejecutan la misma sesión guionada en
`dev.sh check`: un comando de juego rechazado sin consentimiento, comprado después de darlo y
luego un evento del host.
