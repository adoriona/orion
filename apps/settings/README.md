# @adoriona/orion-example-settings

A settings screen built with Orion: volume with steps, music and subtitle switches and a language
picker. Every change is a host command (`settings.setVolume`, `settings.toggle`,
`settings.setLanguage`) and the screen redraws from the state the host publishes back; rejected
commands show their error. It reads the demo's sample host (`../demo/host.schema.json`); the
preview uses the sample host's mocks. `pnpm build:examples` writes `dist/`, which
`dev.sh demo settings` runs natively.

## Public files

- `src/main.tsx`: entry; creates the React root and renders `App`.
- `src/App.tsx`: the list of rows and the error line.
- `src/Row.tsx`: a labelled row.
- `src/Volume.tsx`, `src/Toggle.tsx`, `src/Language.tsx`: the controls.
- `src/style.css`: the styles, compiled by the Vite plugin.
- `src/host.d.ts`: generated from the host schema; do not edit.
- `mocks/`: the sample host module the preview loads.
- `vite.config.ts`: the React and Orion plugins, the font and the host schema.

## Diagram

```mermaid
graph LR
  App[App.tsx] --> Row[Row.tsx]
  App --> Volume[Volume.tsx]
  App --> Toggle[Toggle.tsx]
  App --> Language[Language.tsx]
  Volume --> Hooks["@adoriona/orion-react host hooks"]
  Toggle --> Hooks
  Language --> Hooks
  Hooks --> Host["@adoriona/orion-host"]
  Schema["../demo/host.schema.json"] --> Types[host.d.ts]
  Mocks[mocks] --> Preview["@adoriona/orion-preview"]
```
