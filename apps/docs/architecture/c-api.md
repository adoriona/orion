# C API

`packages/orion-capi` lets a host written in C, C++ or anything with a C FFI run an Orion UI. The
host keeps its own window, renderer and input: Orion takes input and host state, runs the UI, and
returns a display list the host draws. Nothing in the core changes per host
([ADR 0001](../adr/0001-rust-core-with-c-api)).

- `include/orion.h`: the C header, generated from the Rust code by cbindgen and checked in.
  `dev.sh header` regenerates it; a test fails when it is stale.
- `include/orion.hpp`: a header-only C++17 wrapper (`orion::Runtime`, exceptions, RAII).
- The crate builds `liborion_capi.a` and a shared library. A static link on Linux also needs
  `-lpthread -ldl -lm`.

## Lifecycle

```c
OrionConfig config = {0};
config.abi_version = ORION_ABI_VERSION;
config.bundle_dir = "ui/dist";             /* what the Vite plugin wrote */
config.host_schema_json = schema_text;     /* optional: the host API */
config.width = 1280; config.height = 720; config.scale = 1;
char error[512];
OrionRuntime *ui = orion_runtime_new(&config, error, sizeof error);
if (!ui) { fprintf(stderr, "%s\n", error); return 1; }
/* ... frames ... */
orion_runtime_free(ui);
```

`abi_version` must match the header the host was built with. A bundle that needs a newer CSS
contract or another host API version is refused here, with the reason in `error`.

| Version | What changed for a host                                                                        |
| ------- | ---------------------------------------------------------------------------------------------- |
| 4       | `OrionDrawItem` has `pixelated`. The struct is larger: build the host again with this header   |
| 3       | `OrionDrawItem` has `source` and `matrix`; the pointer calls and `orion_action` give an answer |

## One frame

```c
orion_pointer_move(ui, x, y);              /* input since the last frame */
orion_set_state(ui, "shop.coins", "28");   /* host state, as JSON */
bool changed;
orion_update(ui, now_ms, &changed);        /* timers, the bridge batch, layout */
size_t n;
const OrionCommand *cmds = orion_take_commands(ui, &n);
for (size_t i = 0; i < n; i++) orion_reply(ui, cmds[i].id, handle(&cmds[i]), NULL);
const OrionGlyphUpload *glyphs = orion_take_glyph_uploads(ui, &n);  /* new glyph masks */
uint32_t w, h;
const OrionDrawItem *items = orion_display_list(ui, &n, &w, &h);
```

Functions return `OrionStatus`. On `ORION_STATUS_ERROR`, `orion_last_error` has the message.
Pointers returned by the API stay valid until the next call to the same function (or
`orion_update` for the display list); copy what must live longer.

## When something goes wrong

| Status                          | Meaning                                               | The runtime afterwards     |
| ------------------------------- | ----------------------------------------------------- | -------------------------- |
| `ORION_STATUS_ERROR`            | this call failed: bad JSON, an error in the UI's code | keeps working              |
| `ORION_STATUS_INVALID_ARGUMENT` | a null runtime or an unknown action or key            | keeps working              |
| `ORION_STATUS_LIMIT_EXCEEDED`   | a community UI passed its memory or time limit        | stopped: free it           |
| `ORION_STATUS_CRASHED`          | a failure inside Orion itself                         | does nothing more: free it |

A crash never unwinds into the host and never touches other runtimes. After one:

- every function that returns a status answers `ORION_STATUS_CRASHED` without running anything;
  the ones that return a pointer or a bool answer null, a count of 0 or false;
- `orion_last_error` keeps the message, worth logging;
- `orion_display_list` keeps returning the last list it gave out, so the host can leave the last
  frame on screen while it prepares the next one;
- `orion_runtime_free` works, and `orion_runtime_new` starts the same bundle again. The new runtime
  starts from nothing: send the host state again, and upload its glyphs and images again.

If `orion_runtime_new` itself crashes it returns null with the message in `error`. This needs a
library built with unwinding panics, the default in every profile of this repository; built with
`panic = "abort"`, a crash ends the process. A panic in Rust also prints a line to standard error.

## Drawing the display list

Items come in paint order. Coordinates are physical pixels, colors are RGBA in 0..1 as written in
the CSS, and blending is premultiplied (`dst = src + dst * (1 - src.a)`).

| Kind                    | Fields                                                                     | Draw                                                                                                                                                                                                                                                                                                                                                           |
| ----------------------- | -------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `ORION_DRAW_KIND_RECT`  | `rect`, `color`, `radius`, `border_widths`, `border_color`, `border_sides` | rounded box; coverage from its signed distance at the pixel center, the background covers the whole box and the border is drawn over it in the ring between the outer edge and `border_widths` inside it (a transparent border shows the background, as in CSS). Only the sides in `border_sides` are drawn: a box with borders of two colors is several items |
| `ORION_DRAW_KIND_GLYPH` | `rect`, `color`, `glyph`                                                   | the 8-bit mask uploaded for `glyph`, stretched over `rect` (one to one unless the text is scaled), times `color`                                                                                                                                                                                                                                               |
| `ORION_DRAW_KIND_IMAGE` | `rect`, `image`, `radius`, `color` (alpha is the opacity)                  | the picture uploaded for `image`, stretched over `rect`, clipped to the rounded box; for a `host:` texture registered without pixels, the host's own texture                                                                                                                                                                                                   |

Every item has a `clip` rect; pixels outside it are skipped.

An item with `turned` belongs to a box that is rotated, flipped or stretched unevenly. Its `rect` and
`clip` are as if it were not, `matrix` takes a point from there to the screen (`x' = a x + c y + e`,
`y' = b x + d y + f`), and `screen_clip` is a second clip, on screen. To draw it, take each pixel
back through the inverse of `matrix` and apply the table above. Straight edges need smoothing then,
except between the pieces of one frame, which have `joined`. A host that ignores these fields draws
such boxes upright, in the wrong place.

The GPU renderer in `orion-wgpu` and
the small software rasterizer in `apps/host-cpp` follow these rules and agree to within 1/255
per channel.

Glyph masks arrive once each through `orion_take_glyph_uploads`: keep them in an atlas keyed by
`(font, glyph, size)`. Pictures arrive the same way through `orion_take_image_uploads`, keyed by
their id; see [Images](./images).

## Input

| Function                                                                         | For                                              |
| -------------------------------------------------------------------------------- | ------------------------------------------------ |
| `orion_pointer_move`, `orion_pointer_down`, `orion_pointer_up`, `orion_scroll`   | the mouse                                        |
| `orion_pointer_rest`                                                             | where the mouse is before it first moves         |
| `orion_action` with `ORION_ACTION_*`                                             | gamepad and keyboard navigation                  |
| `orion_touch_start`, `orion_touch_move`, `orion_touch_end`, `orion_touch_cancel` | one call per finger                              |
| `orion_text_input`, `orion_key` with `ORION_KEY_*`, `orion_text_input_rect`      | text fields and the soft keyboard                |
| `orion_animating`, `orion_set_reduced_motion`                                    | transitions, animations and flings               |
| `orion_set_image`                                                                | pictures for `<img>`, including `host:` textures |
| `orion_accessibility_json`, `orion_set_text_scale`                               | screen readers and text size                     |

See [Input and focus](./input), [Animations](./animations) and [Accessibility](./accessibility).
`ORION_ABI_VERSION` is 4. Since 3, draw items carry the piece of the picture to draw (`source`) and its tint
(`color`) and the place of a turned box (`matrix`), and the pointer calls and `orion_action` answer.

The pointer calls take a `bool *over` and `orion_action` a `bool *taken`, both may be null: whether the
pointer is over the UI, and whether the UI took the step. See
[Sharing the pointer with the game](./input#sharing-the-pointer-with-the-game).

## Host bridge

The same bridge as in Rust ([Host bridge](./host-bridge)): `orion_set_state` and `orion_emit` take
JSON, commands arrive with JSON arguments and are answered with `orion_reply` (a JSON result, or an
error string). Values are checked against the schema.

## Community UIs

`config.community = true` runs the bundle as untrusted code: memory and per-call time limits
(`memory_limit`, `time_limit_ms`, 0 for the defaults) and only the permissions that need no
consent. `orion_requested_permissions` tells the host what the bundle asks for, so it can show
the player the ones that need a yes (`ORION_PERMISSION_COMMAND_GAMEPLAY`) and then call
`orion_grant_permissions`. A UI that hits a limit is stopped: every call then returns
`ORION_STATUS_LIMIT_EXCEEDED`, and the host frees the runtime and shows its own screen. See
[Host bridge](./host-bridge#community-uis).

## C++

```cpp
orion::Config config;
config.bundle_dir = "ui/dist";
config.host_schema_json = schema;
orion::Runtime ui(config);                 // throws orion::Error with the reason
ui.set_state("shop.coins", "40");
ui.update(now_ms);
for (const OrionCommand& c : ui.take_commands()) ui.reply(c.id, handle(c));
for (const OrionDrawItem& item : ui.display_list().items) draw(item);
```

`orion::LimitExceeded` (a subclass of `orion::Error`) is thrown when a community UI is stopped,
and `orion::Crashed` after a failure inside Orion.

## Example hosts

- `apps/host-cpp`: C++17 on `orion.hpp`, a shop with its state on the C++ side, a software
  rasterizer to PPM. Built with plain g++ by `dev.sh hosts`; a `CMakeLists.txt` is included.
- `apps/host-rust`: the same session in Rust on `orion-js`, rendered with `orion-wgpu`.

Both load `apps/shop`, a UI with its own schema, and run the same scripted session in
`dev.sh check`: a gameplay command refused without consent, then bought after it, then an event
from the host.
