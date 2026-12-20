# @adoriona/orion-example-inventory

An inventory screen built with Orion: item cards from the host's `inventory.items`, a details
panel with Use and Drop commands, gold and health, and a message line for command results and
`inventory.gained` events. It reads the demo's sample host (`../demo/host.schema.json`); the
preview uses the sample host's mocks. `pnpm build:examples` writes `dist/`, which
`dev.sh demo inventory` runs natively.

## Public files

- `src/main.tsx`: entry; creates the React root and renders `App`.
- `src/App.tsx`: header, grid, selection and the message line.
- `src/ItemCard.tsx`: one item.
- `src/Details.tsx`: the selected item and its commands.
- `src/style.css`: the styles, compiled by the Vite plugin.
- `src/host.d.ts`: generated from the host schema; do not edit.
- `mocks/`: the sample host modules the preview loads.
- `vite.config.ts`: the React and Orion plugins, the font and the host schema.

## Diagram

```mermaid
graph LR
  App[App.tsx] --> Card[ItemCard.tsx]
  App --> Details[Details.tsx]
  App --> Hooks["@adoriona/orion-react host hooks"]
  Details --> Hooks
  Hooks --> Host["@adoriona/orion-host"]
  Schema["../demo/host.schema.json"] --> Types[host.d.ts]
  Mocks[mocks] --> Preview["@adoriona/orion-preview"]
```
