# @adoriona/orion-vite

Vite plugin for Orion apps. It compiles each imported CSS file into an Orion style table at build
time and fails the build with file, line and column when the CSS uses something the core cannot
draw (with `ORION_CSS_ERRORS=report` it keeps the valid rules and writes the errors to
`orion.json` instead; in dev it reports them to the preview page). In dev it serves the preview
page backed by `@adoriona/orion-preview` (`wasm` or `dom` mode, with the host mocks); in build it
emits one IIFE bundle (`app.js`), the fonts and an `orion.json` manifest. With a `host` schema it
generates `host.d.ts` and the `virtual:orion-host` module (schema and mocks). When the project
depends on an Orion adapter it pre-bundles that framework once (React, Preact) and points `vue`
imports at `@adoriona/orion-vue`. It depends on Vite 8.

## Public files

- `src/index.ts`: package entry; default export `orion()`, plus `compileCss`, `formatErrors`,
  `hostTypes` and types.
- `src/plugin.ts`: `orion()`, wires the hooks below into one plugin.
- `src/options.ts`: `OrionOptions` (`entry`, `fonts`, `host`, `mocks`, `hostTypes`, `preview`).
- `src/fonts.ts`, `src/font-file.ts`: the fonts of the bundle, their families and weights.
- `src/css/fonts.ts`: `font-family` and `font-weight`, checked against those fonts.
- `src/css/compile-css.ts`: `compileCss`, CSS source to style table plus lint errors.
- `src/css/transition.ts`, `src/css/transform.ts`, `src/css/animation.ts`, `src/css/keyframes.ts`:
  everything that moves.
- `src/css/format-errors.ts`: `formatErrors`, `file:line:column: message` lines.
- `src/css/types.ts`: `StyleTable`, `CssError` and the rest of the table types.
- `src/css/properties.ts`: the supported properties and how each one expands.
- `src/css/messages.ts`: every lint message.
- `src/css-module.ts`, `src/css-errors.ts`: the virtual CSS modules (a sheet that puts itself on, or
  only its table with `?table`) and how lint errors are handled (fail, report or notify).
- `src/host-types.ts`: `hostTypes`, host schema to `host.d.ts` text.
- `src/host-module.ts`: `virtual:orion-host` and writing `host.d.ts`.
- `src/adapter-deps.ts`: per-adapter Vite settings (dedupe, pre-bundling, the Vue alias).
- `src/bridge.ts`: names of the globals the generated CSS modules write.

## Diagram

```mermaid
graph LR
  Plugin[plugin.ts] --> CssModule[css-module.ts]
  Plugin --> Server[preview-server.ts]
  Plugin --> Build[build-config.ts]
  Plugin --> Assets[bundle-assets.ts]
  CssModule --> Compile[css/compile-css.ts]
  Compile --> Selector[css/parse-selector.ts]
  Compile --> Expand[css/expand-declaration.ts]
  Compile --> Keyframes[css/keyframes.ts]
  Expand --> Props[css/properties.ts]
  Props --> Longhands[css/longhands.ts]
  Props --> Shorthands[css/shorthands.ts]
  Server --> Html[preview-html.ts]
  Plugin --> HostModule[host-module.ts] --> HostTypes[host-types.ts]
  CssModule --> CssErrors[css-errors.ts]
```
