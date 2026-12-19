# 0002. QuickJS-ng through rquickjs, no JIT

- **Status:** Accepted
- **Date:** 2026-12-16

## Context

UI code is JavaScript. Many target platforms forbid or discourage a JIT, so the engine must be
fast enough as an interpreter. It also needs to be small, start quickly, embed cleanly from Rust,
and allow one isolated runtime per UI with its own memory cap. Modern syntax is not a factor: Vite
lowers it at build time.

## Decision

Use QuickJS-ng through the rquickjs bindings, without a JIT. `orion-js` adds what the UI code
expects from a page: `setTimeout`, `setInterval`, `queueMicrotask`, `requestAnimationFrame`,
`performance.now` and `console`, all driven by the host's frame clock.

## Consequences

- One runtime per UI, each with its own heap and a memory limit.
- Timers and animation frames run inside `update`, never on their own thread.
- Built-in APIs the engine lacks (such as full `Intl`) cannot be added by the build.
- Other engines will be measured against our real UI in phase O2; the engine is swapped if it
  misses the frame budget. The rest of Orion only sees `orion-js`.
- No prebuilt Android bindings: building for Android needs bindgen and the NDK.
