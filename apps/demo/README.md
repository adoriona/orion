# orion-demo

Runs a built UI (a `dist/` folder with `app.js`, `orion.json` and fonts) natively with
`orion-js` and `orion-wgpu`, in a window or headless. Headless runs can click on their own, save
screenshots or frame sequences and check text with `--expect`, which CI uses on a software GPU.

```sh
packages/tooling/dev.sh demo
packages/tooling/dev.sh demo --headless --frames 120 --auto-click 10 --expect count=11
```

## Public files

- `src/main.rs`: picks the window or the headless run
- `src/options.rs`: command line options
- `src/bundle.rs`: loads a `dist/` folder into a `UiRuntime`
- `src/window.rs`, `src/headless.rs`: the two runs
- `src/gpu.rs`: device and surface setup
- `src/auto_click.rs`, `src/stats.rs`: automatic clicks and frame timings
- `src/messages.rs`: output texts

## Diagram

```mermaid
graph LR
  Options --> Bundle[bundle] --> UiRuntime
  UiRuntime --> Window[window] --> Surface
  UiRuntime --> Headless[headless] --> Offscreen --> Png[PNG, --expect]
  AutoClick[auto_click] --> UiRuntime
  Stats[stats] --> Window
  Stats --> Headless
```
