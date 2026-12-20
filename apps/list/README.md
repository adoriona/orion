# @adoriona/orion-example-list

A long scrolling list in React: 500 rows of four columns inside a 400 px box with
`overflow-y: auto`. The mouse wheel scrolls it, rows outside the box are clipped and culled, and
clicking a row selects it and clicking it again clears the selection. Rows are memoised, so a click re-renders only the rows that change. It is the reference screen for large documents and the incremental
restyle and layout path. `pnpm build:examples` writes `dist/`, which `dev.sh demo list` runs
natively; `--scroll <px>` scrolls it every frame in headless runs.

## Public files

- `src/main.tsx`: entry; renders `App` on the UI root.
- `src/App.tsx`: the header, the scrolling rows and the status line.
- `src/rows.ts`: the generated row data.
- `src/style.css`: the styles, compiled by the Vite plugin.
- `vite.config.ts`: React, the Orion plugin and the bundled font.

## Diagram

```mermaid
graph LR
  Main[main.tsx] --> App[App.tsx]
  App --> Rows[rows.ts]
  App --> Css[style.css]
  Main --> React["@adoriona/orion-react"]
  Css --> Vite["@adoriona/orion-vite"]
  Vite --> Dist["dist: app.js, orion.json, fonts"]
```
