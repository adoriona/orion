# orion-js

Runs a UI bundle in QuickJS-ng next to an `orion-core` `Ui`: timers, animation frames, console
output, and the bridge that carries op batches into the core and pointer events back to the page.

## Public files

- `src/lib.rs`: the crate's re-exports
- `src/ui_runtime.rs`: `UiRuntime`, a `Ui` plus the JS runtime that drives it
- `src/js_runtime.rs`: `JsRuntime`, the QuickJS-ng context, memory limit and evaluation
- `src/collector.rs`: when the garbage collector runs
- `src/bridge.rs`, `src/prelude.js`: the names and the prelude shared with the JS side
- `src/log.rs`: `LogLevel` and `LogSink`, where console output goes
- `src/error.rs`, `src/messages.rs`: `Error`, `JsError` and their texts

## Diagram

```mermaid
graph LR
  Host --> UiRuntime
  UiRuntime --> JsRuntime[JsRuntime + prelude]
  JsRuntime -->|op batches| Ui[orion-core Ui]
  Ui -->|UiEvent| JsRuntime
  JsRuntime --> LogSink
```
