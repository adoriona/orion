# Roadmap

Each phase ends with a test that shows it works. Dates are not fixed.

## O0. Skeleton (done)

Repository, Cargo and CI, QuickJS-ng embedded, the core drawing boxes and text from a React
component through the wgpu demo, and the preview prototype (Vite and the WASM core on a canvas).

Test: a React counter at 60 fps, with CSS reloading on the canvas without losing state. Passed on
Linux.

**Pending: Android.** rquickjs ships no prebuilt bindings for Android, so the build needs bindgen
and the Android NDK. That setup is not done yet.

## O1. First real UI

- Complete generic examples: an inventory, a HUD, a settings screen.
- Modules registered by the host.
- A preview mode that renders through the browser DOM with mocked host data, for debugging.
- The host bridge: key subscriptions, events, commands, and a generated `.d.ts` for the host API
  ([ADR 0006](./adr/0006-host-bridge-key-subscriptions)).
- The standalone React DevTools.

Test: the same example gives the same CSS errors in the browser and in the demo.

## O2. Complete core

- Retained display list, text shaping and bidirectional text, fallback fonts.
- Adapters for Vue, Solid and Preact over the same minimal DOM.
- WASM preview as the default mode.
- Headless screenshot tests, a first benchmark run, and measurements of other JS engines.
- Version 1 of the CSS contract with its lint.

Test: three reference screens measured against other UI runtimes, and the inventory also written
in Vue.

## O3. C API and example hosts

- C API 0.x with a C++ header (cbindgen plus a thin wrapper, [ADR 0001](./adr/0001-rust-core-with-c-api)).
- An example host in C++ and another in Rust, Android included.
- Isolated community UIs: one runtime per UI, memory and time limits, permissions
  ([ADR 0007](./adr/0007-community-ui-permissions)), and a host API version.

Test: two different hosts without touching the core. From here an outside project can adopt
Orion.

## O4. Game quality

Spatial focus with a gamepad, touch, the on-screen keyboard on Android, animations and
transitions, accessibility.

Test: the examples are fully usable with only a gamepad, and with only touch.

## O5. 1.0

DevTools and an inspector, published benchmarks, documentation, and a stable API under semantic
versioning.

Test: a project that is not ours uses it.
