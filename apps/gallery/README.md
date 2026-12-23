# @adoriona/orion-example-gallery

A box of supplies in React that shows how far CSS goes with two small pictures. Every icon is a
piece of one sheet (`object-view-box`), every panel and button stretches the same frame in nine
pieces (`border-image`), and one white drawing takes the colour of each material (`-orion-tint`).
The slots sit in a grid, each count hangs over its neighbours (`z-index`), a long name ends in an
ellipsis and the notes keep their line breaks. The chosen piece sways (`@keyframes`, `rotate()`), and
its portrait grows into place: it has a `key`, so a new choice starts the animation again.
The arrows go round at the ends of the grid (`data-focus-wrap`), and a press on a count reaches the
slot under it (`pointer-events`).
`pnpm build:examples` writes `dist/`, which `dev.sh demo gallery` runs natively.

## Public files

- `src/main.tsx`: entry; renders `App` on the UI root.
- `src/App.tsx`: the slots, the details and the button that changes the material.
- `src/supplies.ts`: the names, their cell in the sheet and the materials.
- `src/style.css`: the styles, compiled by the Vite plugin.
- `src/art/`: the icon sheet and the frame.
- `vite.config.ts`: React, the Orion plugin and the font.

## Diagram

```mermaid
graph LR
  Main[main.tsx] --> App[App.tsx]
  App --> Supplies[supplies.ts]
  App --> Css[style.css]
  App --> Art[art/icons.png]
  Css --> Frame[art/frame.png]
  Main --> React["@adoriona/orion-react"]
  Vue["apps/gallery-vue"] --> Supplies
  Vue --> Css
```
