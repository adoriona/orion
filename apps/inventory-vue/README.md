# @adoriona/orion-example-inventory-vue

The inventory example written in Vue: the same screen, styles and sample host as
`apps/inventory`, built from single-file components with `@vitejs/plugin-vue` and rendered by
`@adoriona/orion-vue`. Item cards come from the host's `inventory.items`, the details panel runs
the Use and Drop commands, and the message line shows command results and `inventory.gained`
events. `pnpm build:examples` writes `dist/`, which `dev.sh demo inventory-vue` runs natively.

## Public files

- `src/main.ts`: entry; creates the Vue app and mounts it on the UI root.
- `src/App.vue`: header, grid, selection and the message line.
- `src/ItemCard.vue`: one item.
- `src/Details.vue`: the selected item and its commands.
- `src/item.ts`: the `Item` type from the host state.
- `src/style.css`: the styles (the same file as the React inventory), compiled by the Vite plugin.
- `src/vue-modules.d.ts`: lets TypeScript import `.vue` files.
- `src/host.d.ts`: generated from the host schema; do not edit.
- `mocks/`: the sample host modules the preview loads.
- `vite.config.ts`: the Vue and Orion plugins, the font and the host schema.

## Diagram

```mermaid
graph LR
  Main[main.ts] --> App[App.vue]
  App --> Card[ItemCard.vue]
  App --> Details[Details.vue]
  App --> Composables["@adoriona/orion-vue composables"]
  Details --> Composables
  Composables --> Host["@adoriona/orion-host"]
  Schema["../demo/host.schema.json"] --> Types[host.d.ts]
  Mocks[mocks] --> Preview["@adoriona/orion-preview"]
```
