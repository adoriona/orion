# @adoriona/orion-example-counter

A small React counter built with Orion: a title, a count, two buttons and a frame counter. It uses
`@adoriona/orion-react` for rendering and `@adoriona/orion-vite` for the CSS, the preview page and
the bundle. `pnpm build:examples` writes `dist/app.js`, `dist/orion.json` and `dist/fonts/`, which
the native demo and the QuickJS tests load.

## Public files

- `src/main.tsx`: entry; creates the React root and renders `App`.
- `src/App.tsx`: the counter component.
- `src/use-frame-count.ts`: hook that counts animation frames.
- `src/style.css`: the styles, compiled by the Vite plugin.
- `vite.config.ts`: the React and Orion plugins and the bundled font.

## Diagram

```mermaid
graph LR
  Main[main.tsx] --> App[App.tsx]
  App --> Frames[use-frame-count.ts]
  App --> Css[style.css]
  Main --> React["@adoriona/orion-react"]
  Css --> Vite["@adoriona/orion-vite"]
  Vite --> Dist["dist: app.js, orion.json, fonts"]
```
