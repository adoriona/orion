# @adoriona/orion-example-shop

A shop screen with its own host schema (`host.schema.json`): coins and the item list are host state,
buying is the `shop.buy` command and `shop.restocked` is an event. It is the UI the example hosts in
`apps/host-cpp` and `apps/host-rust` load, so it does not use the demo's sample host. The preview
uses the mock in `mocks/`. `pnpm build:examples` writes `dist/`.

## Public files

- `host.schema.json`: the shop's host API.
- `src/main.tsx`: entry; creates the React root and renders `App`.
- `src/App.tsx`: header with coins, item rows and the message line.
- `src/ItemRow.tsx`: one item with its stock, price and buy button.
- `src/messages.ts`: UI texts.
- `src/style.css`: the styles, compiled by the Vite plugin.
- `src/host.d.ts`: generated from the host schema; do not edit.
- `mocks/`: the shop module the preview loads.
- `vite.config.ts`: the React and Orion plugins, the font and the host schema.

## Diagram

```mermaid
graph LR
  App[App.tsx] --> Row[ItemRow.tsx]
  App --> Hooks["@adoriona/orion-react host hooks"]
  Hooks -->|shop.coins, shop.items| Host[host]
  Hooks -->|shop.buy| Host
  Host -->|shop.restocked| Hooks
```
