# @adoriona/orion-example-gallery-vue

The gallery example written in Vue. It takes the styles, the pictures and the list of supplies from
`apps/gallery`, so both show the same screen pixel for pixel. `pnpm build:examples` writes `dist/`,
which `dev.sh demo gallery-vue` runs natively.

## Public files

- `src/main.ts`: entry; creates the Vue app and mounts it on the UI root.
- `src/App.vue`: the whole screen.
- `src/vue-modules.d.ts`: lets TypeScript import `.vue` files.
- `vite.config.ts`: the Vue and Orion plugins and the font.

## Diagram

```mermaid
graph LR
  Main[main.ts] --> App[App.vue]
  App --> Vue["@adoriona/orion-vue"]
  App --> Css["apps/gallery/src/style.css"]
  App --> Supplies["apps/gallery/src/supplies.ts"]
  App --> Art["apps/gallery/src/art"]
```
