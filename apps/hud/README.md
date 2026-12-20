# @adoriona/orion-example-hud

A game HUD built with Orion: a player card with health and energy bars, a clock, toasts for
events from the host and a Rest button that sends a command. It reads the demo's sample host
(`../demo/host.schema.json`) through `@adoriona/orion-react`'s host hooks; the preview uses the
sample host's mocks. `pnpm build:examples` writes `dist/`, which `dev.sh demo hud` runs natively.

## Public files

- `src/main.tsx`: entry; creates the React root and renders `App`.
- `src/App.tsx`: layout, toasts for `player.levelUp` and `inventory.gained`, the Rest command.
- `src/PlayerCard.tsx`, `src/Bar.tsx`: name, level and the segmented bars.
- `src/Clock.tsx`: day and time from the `clock` module.
- `src/use-toasts.ts`: short-lived messages.
- `src/style.css`: the styles, compiled by the Vite plugin.
- `src/host.d.ts`: generated from the host schema; do not edit.
- `mocks/`: the sample host modules the preview loads.
- `vite.config.ts`: the React and Orion plugins, the font and the host schema.

## Diagram

```mermaid
graph LR
  App[App.tsx] --> Card[PlayerCard.tsx] --> Bar[Bar.tsx]
  App --> Clock[Clock.tsx]
  App --> Toasts[use-toasts.ts]
  Card --> Hooks["@adoriona/orion-react host hooks"]
  Clock --> Hooks
  App --> Hooks
  Hooks --> Host["@adoriona/orion-host"]
  Schema["../demo/host.schema.json"] --> Types[host.d.ts]
  Mocks[mocks] --> Preview["@adoriona/orion-preview"]
```
