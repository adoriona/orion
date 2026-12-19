# @adoriona/orion-vite

Vite plugin for Orion apps. It compiles each imported CSS file into an Orion style table at build
time and fails the build with file, line and column when the CSS uses something the core cannot
draw. In dev it serves a canvas preview page backed by `@adoriona/orion-preview`; in build it emits
one IIFE bundle (`app.js`), the fonts and an `orion.json` manifest. It depends on Vite 8.

## Public files

- `src/index.ts`: package entry; default export `orion()`, plus `compileCss`, `formatErrors` and types.
- `src/plugin.ts`: `orion()`, wires the hooks below into one plugin.
- `src/options.ts`: `OrionOptions` (`entry`, `fonts`).
- `src/css/compile-css.ts`: `compileCss`, CSS source to style table plus lint errors.
- `src/css/format-errors.ts`: `formatErrors`, `file:line:column: message` lines.
- `src/css/types.ts`: `StyleTable`, `CssError` and the rest of the table types.
- `src/css/properties.ts`: the supported properties and how each one expands.
- `src/css/messages.ts`: every lint message.
- `src/bridge.ts`: names of the style globals the generated CSS modules write.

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
  Expand --> Props[css/properties.ts]
  Props --> Longhands[css/longhands.ts]
  Props --> Shorthands[css/shorthands.ts]
  Server --> Html[preview-html.ts]
```
