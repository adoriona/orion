# @adoriona/orion-example-menu

A pause menu in React that cycles through Arabic (right to left), Thai and English. It exercises
text shaping, bidi, line breaking without spaces and font fallback: the menu bundles a Latin, an
Arabic and a Thai font, and each glyph comes from the first one that covers it. The `.primary`
button switches language, and `direction: rtl` mirrors the layout. `pnpm build:examples` writes
`dist/`, which `dev.sh demo menu` runs natively.

## Public files

- `src/main.tsx`: entry; renders `App` on the UI root.
- `src/App.tsx`: the menu, its items and the language button.
- `src/languages.ts`: the texts and direction of each language.
- `src/style.css`: the styles, compiled by the Vite plugin.
- `vite.config.ts`: React, the Orion plugin and the three bundled fonts.

## Diagram

```mermaid
graph LR
  Main[main.tsx] --> App[App.tsx]
  App --> Languages[languages.ts]
  App --> Css[style.css]
  Main --> React["@adoriona/orion-react"]
  Css --> Vite["@adoriona/orion-vite"]
  Vite --> Dist["dist: app.js, orion.json, fonts"]
```
