# orion-demo

Runs a built UI (a `dist/` folder with `app.js`, `orion.json` and fonts) natively with
`orion-js` and `orion-wgpu`, in a window or headless. Headless runs can click on their own, save
screenshots or frame sequences and check text with `--expect`, which CI uses on a software GPU.

It also hosts a sample host: `host.schema.json` declares the `player`, `clock`, `inventory` and
`settings` modules, `src/sample_host` simulates them in Rust and answers their commands, and
`mocks/` mirrors the same behaviour for the browser preview. CSS errors that a build reports in
`orion.json` (`ORION_CSS_ERRORS=report`) are printed and drawn in a panel over the UI.

```sh
packages/tooling/dev.sh demo
packages/tooling/dev.sh demo inventory --headless --frames 120 --auto-click 60 --shot out.png
packages/tooling/dev.sh demo hud --headless --expect-error "float is not supported"
```

## Public files

- `src/main.rs`: picks the window or the headless run
- `src/options.rs`: command line options
- `src/bundle.rs`: loads a `dist/` folder into a `Bundle` (runtime, sample host, error overlay)
- `src/window.rs`, `src/headless.rs`: the two runs
- `src/gpu.rs`, `src/layers.rs`: device and surface setup, and the UI plus overlay render pass
- `src/overlay.rs`, `src/overlay.style.json`: the CSS error panel
- `src/sample_host.rs`, `src/sample_host/`: the sample host and its modules
- `src/auto_click.rs`, `src/stats.rs`: automatic clicks and frame timings
- `src/messages.rs`: output texts
- `host.schema.json`: the sample host schema
- `mocks/`: the sample host for the browser preview (`@adoriona/orion-sample-host/mocks/*`)

## Diagram

```mermaid
graph LR
  Options --> Bundle[bundle] --> UiRuntime
  Bundle --> SampleHost[sample_host] -- "state, events, replies" --> UiRuntime
  UiRuntime -- commands --> SampleHost
  Bundle --> Overlay[overlay]
  UiRuntime --> Layers[layers]
  Overlay --> Layers
  Layers --> Window[window] --> Surface
  Layers --> Headless[headless] --> Offscreen --> Png[PNG, --expect]
  Schema[host.schema.json] --> SampleHost
  Schema --> Mocks[mocks]
```
