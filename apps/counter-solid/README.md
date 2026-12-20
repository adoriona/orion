# @adoriona/orion-example-counter-solid

The counter example written in Solid: a title, a count, two buttons and a frame counter, with the
same styles as `apps/counter`. `vite-plugin-solid` compiles the JSX in universal mode against
`@adoriona/orion-solid`. `pnpm build:examples` writes `dist/`, which `dev.sh demo counter-solid`
runs natively.

## Public files

- `src/main.tsx`: entry; renders `App` on the UI root.
- `src/App.tsx`: the counter component.
- `src/use-frame-count.ts`: a signal that counts animation frames.
- `src/style.css`: the styles, compiled by the Vite plugin.
- `vite.config.ts`: the Solid plugin in universal mode, the Orion plugin and the bundled font.

## Diagram

```mermaid
graph LR
  Main[main.tsx] --> App[App.tsx]
  App --> Frames[use-frame-count.ts]
  App --> Css[style.css]
  Main --> Solid["@adoriona/orion-solid"]
  Css --> Vite["@adoriona/orion-vite"]
  Vite --> Dist["dist: app.js, orion.json, fonts"]
```
