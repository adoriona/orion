# @adoriona/orion-example-counter-preact

The counter example written in Preact: a title, a count, two buttons and a frame counter, with
the same styles as `apps/counter`. Vite compiles the JSX with Preact's automatic runtime and
`@adoriona/orion-preact` mounts it. `pnpm build:examples` writes `dist/`, which
`dev.sh demo counter-preact` runs natively.

## Public files

- `src/main.tsx`: entry; renders `App` on the UI root.
- `src/App.tsx`: the counter component.
- `src/use-frame-count.ts`: hook that counts animation frames.
- `src/style.css`: the styles, compiled by the Vite plugin.
- `vite.config.ts`: Preact's JSX runtime, the Orion plugin and the bundled font.

## Diagram

```mermaid
graph LR
  Main[main.tsx] --> App[App.tsx]
  App --> Frames[use-frame-count.ts]
  App --> Css[style.css]
  Main --> Preact["@adoriona/orion-preact"]
  Css --> Vite["@adoriona/orion-vite"]
  Vite --> Dist["dist: app.js, orion.json, fonts"]
```
