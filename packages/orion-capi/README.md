# orion-capi

The C API for hosts that are not written in Rust. A host loads a built UI bundle, feeds it input and
host state, answers its commands and draws the display list it gets back with its own renderer. The
header `include/orion.h` is generated from the Rust code by cbindgen and checked in;
`include/orion.hpp` is a header-only C++17 wrapper with RAII and exceptions. The crate builds a
static library and a shared library.

## Public files

- `include/orion.h`: generated C header; regenerate with `dev.sh header` (a test fails when stale).
- `include/orion.hpp`: C++17 wrapper (`orion::Runtime`, `orion::Config`, `orion::Error`).
- `src/lib.rs`: lifecycle, frames and input (`orion_runtime_new`, `orion_update`, `orion_pointer_*`…).
- `src/bridge.rs`: host state, events, commands and replies.
- `src/output.rs`: display list, glyph masks and lookups by class.
- `src/types.rs`: the `repr(C)` structs and enums (`OrionConfig`, `OrionDrawItem`, `OrionCommand`…).
- `src/runtime.rs`: `OrionRuntime`, the owner of the UI runtime and of the buffers returned to C.
- `src/messages.rs`: error texts.
- `cbindgen.toml`: header generation settings.
- `tests/capi.rs`: the API driven like a C host would; `tests/header.rs`: header freshness.

## Diagram

```mermaid
graph LR
  Host[C or C++ host] -->|orion.h / orion.hpp| CApi[orion-capi]
  CApi --> Js[orion-js] --> Core[orion-core]
  CApi -->|display list, glyph masks, commands| Host
```
