# Estructura del repositorio

Rust y TypeScript conviven en un solo repositorio. Todo lo que se ejecuta está en `apps/` y todo
lo reutilizable en `packages/`. Ver [ADR 0008](../adr/0008-repository-layout).

```
apps/demo          bin de Rust `orion-demo`: visor nativo de un build de UI (ventana o headless),
                   y el host de ejemplo (host.schema.json, src/sample_host, mocks/)
apps/counter       ejemplo del contador en React; `vite build` → dist/, `vite` = vista previa en canvas
apps/hud, apps/inventory, apps/settings
                   ejemplos en React sobre el host de ejemplo
apps/shop          tienda en React con su propio esquema de host; la cargan los hosts de ejemplo
apps/host-cpp, apps/host-rust
                   hosts de ejemplo: C++17 sobre la API de C, Rust sobre orion-js
apps/docs          este sitio
packages/orion-*   Rust crates (orion-core, orion-js, orion-wgpu, orion-wasm, orion-capi)
                   and npm packages (orion-dom, orion-react, orion-host, orion-vite, orion-preview)
packages/fonts     Noto Sans (SIL OFL), usada por el ejemplo y los tests
packages/tooling   dev.sh (punto de entrada único), hooks/ (hooks de git), ci/ (chequeo de límites), build-wasm.mjs
```

En la raíz solo quedan `apps/`, `packages/` y la configuración: el workspace de Cargo, el de
pnpm, `tsconfig.json`, la configuración de oxlint y Prettier, `clippy.toml`, `.editorconfig`,
`LICENSE` y `README.md`.

## Dentro de un paquete

Cada app y cada paquete tiene exactamente una carpeta `src/`. Los tests van en `tests/`, al lado.

```
packages/orion-vite/
  README.md
  package.json
  src/
  tests/
```

## README de cada paquete

Todos los paquetes tienen un README con las mismas cuatro partes, para saber siempre dónde mirar:

````md
# orion-core

Qué hace el paquete, en cinco líneas como mucho.

## Public files

- `src/lib.rs`: el tipo `Ui` que maneja el host.
- ...

## Diagram

```mermaid
flowchart LR
  ops --> dom --> style --> layout --> paint
```
````

Los README están en inglés, como el código.

## Quién depende de quién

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
