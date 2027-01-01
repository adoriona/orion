# Roadmap

Each phase ends with a test that shows it works. Dates are not fixed.

## O0. Skeleton (done)

Repository, Cargo and CI, QuickJS-ng embedded, the core drawing boxes and text from a React
component through the wgpu demo, and the preview prototype (Vite and the WASM core on a canvas).

Test: a React counter at 60 fps, with CSS reloading on the canvas without losing state. Passed on
Linux.

**Pending: Android.** rquickjs ships no prebuilt bindings for Android, so they are generated during
the build with bindgen, which needs libclang and the headers of the Android NDK. The library has not
run on a phone yet.

## O1. First real UI (done)

- Complete generic examples: an inventory, a HUD, a settings screen (`apps/inventory`,
  `apps/hud`, `apps/settings`).
- Modules registered by the host (a sample host in `apps/demo`, simulated in Rust and mocked in
  the preview).
- A preview mode that renders through the browser DOM with mocked host data, for debugging.
- The [host bridge](./architecture/host-bridge): key subscriptions, events, commands, and a
  generated `host.d.ts` ([ADR 0006](./adr/0006-host-bridge-key-subscriptions),
  [ADR 0009](./adr/0009-host-bridge-protocol)).

Test: the same example gives the same CSS errors in the browser and in the demo. Passed on Linux:
the HUD with a broken rule shows the same lines in the canvas preview, the DOM preview and the
native viewer.

**Pending: the standalone React DevTools.** Moved to O2.

## O2. Complete core

- Retained display list, text shaping and bidirectional text, fallback fonts.
- Adapters for Vue, Solid and Preact over the same minimal DOM.
- WASM preview as the default mode.
- The standalone React DevTools.
- Headless screenshot tests, a first benchmark run, and measurements of other JS engines.
- Version 1 of the CSS contract with its lint.

Test: three reference screens measured against other UI runtimes, and the inventory also written
in Vue. Passed on Linux: the HUD, a 500-row list and an Arabic/Thai menu are measured in
[Benchmarks](./architecture/benchmarks), and `apps/inventory-vue` matches the React inventory
pixel for pixel.

**Pending: the standalone React DevTools** (the standalone DevTools app is a separate download
that needs an OK) and the Hermes and quickjs-oxide engines in the
[engine measurement](./architecture/js-engines). Moved to O3.

## O3. C API and example hosts (done)

- C API 0.x with a C++ header (cbindgen plus a thin wrapper, [ADR 0001](./adr/0001-rust-core-with-c-api)).
- An example host in C++ and another in Rust, Android included.
- Isolated community UIs: one runtime per UI, memory and time limits, permissions
  ([ADR 0007](./adr/0007-community-ui-permissions)), and a host API version.

Test: two different hosts without touching the core. From here an outside project can adopt
Orion. Passed on Linux: `apps/host-cpp` (C++17 on the [C API](./architecture/c-api), software
rasterizer) and `apps/host-rust` (Rust, GPU renderer) run the same shop as a community UI in
`dev.sh check`, and their frames match within 1/255. See [Embedding Orion](./getting-started/embedding).

**Pending: Android** (the C API needs the NDK build noted in O0), **the standalone React
DevTools, Hermes and quickjs-oxide** (downloads that need an OK), and precompiled QuickJS bytecode
in bundles. Moved to O4.

## O4. Game quality (done)

- Spatial focus with a gamepad or keyboard: eight actions, `:focus-visible`, scroll into view
  ([Input and focus](./architecture/input), [ADR 0010](./adr/0010-spatial-focus-model)).
- Touch: taps, drag scrolling and flings.
- CSS transitions and `translate()` transforms, with reduced motion
  ([Animations](./architecture/animations)).
- `<img>` from the bundle or from host textures ([Images](./architecture/images)), C API ABI 2.
- Text fields with a caret and editing keys, and the box a host opens its soft keyboard on.
- An accessibility tree for screen readers and a text size setting
  ([Accessibility](./architecture/accessibility)).

Test: the examples are fully usable with only a gamepad, and with only touch. Passed on Linux:
`dev.sh scripts` drives every example with pad actions only and again with touch only, plus a
typing run.

**Pending:** Android (the NDK build from O0, and the soft keyboard on a real phone), a screen
reader bridge in the example hosts, `@keyframes` animations, scale and rotation transforms,
nine-slice panels and bitmap fonts, the standalone React DevTools, Hermes and quickjs-oxide
(downloads that need an OK). Moved to O5.

## O5. 1.0

DevTools and an inspector, published benchmarks, documentation, and a stable API under semantic
versioning.

Test: a project that is not ours uses it.
