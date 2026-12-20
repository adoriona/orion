# Repository layout

Rust and TypeScript live in one repository. Everything runnable is under `apps/`, everything
reusable is under `packages/`. See [ADR 0008](../adr/0008-repository-layout).

```
apps/demo          Rust bin `orion-demo`: native viewer of a UI build (window or headless),
                   plus the sample host (host.schema.json, src/sample_host, mocks/)
apps/counter       React counter example; `vite build` → dist/, `vite` dev server = canvas preview
apps/hud, apps/inventory, apps/settings
                   React examples on the sample host
apps/shop          React shop with its own host schema, loaded by the example hosts
apps/host-cpp, apps/host-rust
                   example hosts: C++17 on the C API, Rust on orion-js
apps/docs          this site
packages/orion-*   Rust crates (orion-core, orion-js, orion-wgpu, orion-wasm, orion-capi)
                   and npm packages (orion-dom, orion-react, orion-host, orion-vite, orion-preview)
packages/fonts     Noto Sans (SIL OFL) used by the example and tests
packages/tooling   dev.sh (single entry point), hooks/ (git hooks), ci/ (limits check), build-wasm.mjs
```

The root holds only `apps/`, `packages/` and configuration: the Cargo workspace, the pnpm
workspace, `tsconfig.json`, oxlint and Prettier settings, `clippy.toml`, `.editorconfig`,
`LICENSE` and `README.md`.

## Inside a package

Each app and package has exactly one `src/` folder. Tests go in `tests/` next to it.

```
packages/orion-vite/
  README.md
  package.json
  src/
  tests/
```

## Package READMEs

Every package has a README with the same four parts, so you always know where to look:

````md
# orion-core

What the package does, in five lines at most.

## Public files

- `src/lib.rs`: the `Ui` type a host owns.
- ...

## Diagram

```mermaid
flowchart LR
  ops --> dom --> style --> layout --> paint
```
````

## Who depends on whom

```mermaid
flowchart LR
  demo["apps/demo"] --> js["orion-js"] --> core["orion-core"]
  demo --> wgpu["orion-wgpu"] --> core
  wasm["orion-wasm"] --> core
  wasm --> wgpu
  capi["orion-capi"] --> js
  hostcpp["apps/host-cpp"] --> capi
  hostrust["apps/host-rust"] --> js
  hostrust --> wgpu
  hostcpp -.->|loads| shop["apps/shop"]
  hostrust -.->|loads| shop
  react["orion-react"] --> dom["orion-dom"]
  preview["orion-preview"] --> dom
  preview --> wasm
  counter["apps/counter"] --> react
  counter --> vite["orion-vite"]
  counter --> preview
  examples["apps/hud, inventory, settings"] --> react
  examples --> host["orion-host"]
  react --> host
  preview --> host
```
