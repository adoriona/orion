# Live preview

The preview lets you edit a UI in the browser and see it exactly as the host will draw it. It is
not the browser rendering HTML: it is the Orion core compiled to WASM, drawing with wgpu on a
`<canvas>` (see [ADR 0005](../adr/0005-wasm-preview-on-canvas)).

Start it on an example with:

```sh
packages/tooling/dev.sh preview            # the counter
packages/tooling/dev.sh preview inventory  # or hud, settings
```

## Two modes

| Mode   | How it draws                                                           | Use it for                                    |
| ------ | ---------------------------------------------------------------------- | --------------------------------------------- |
| `wasm` | The core compiled to WASM on a canvas (the default)                    | Pixels exactly as the host draws them         |
| `dom`  | Real browser elements with the core's styles resolved to inline styles | Inspecting the tree with the browser DevTools |

The plugin option `preview` picks the default; `?mode=dom` or `?mode=wasm` in the URL overrides it.
Both modes read the same style tables, apply the same DOM ops with the same errors, and expose the
same probes on `window.__orionPreview` (`backend()`, `node_count()`, `text_by_class()`,
`box_by_class()`).

## Mocked host

When the plugin has a `host` schema, the page loads the `*.mock.ts` files from the `mocks` folder
before the UI and connects them as the host. Mocks are checked against the schema exactly like the
native host checks the real one, so a wrong key or type fails the same way in both. See
[host bridge](./host-bridge).

## How it fits together

```mermaid
flowchart LR
  subgraph node["Vite dev server"]
    plugin["@adoriona/orion-vite"]
    css["style.css"] --> plugin
    tsx["components"] --> react["React plugin<br/>Fast Refresh"]
  end
  subgraph page["Browser page"]
    comp["components + orion-react + orion-dom<br/>(browser JS)"]
    prev["@adoriona/orion-preview"]
    wasm["orion-wasm<br/>core + wgpu renderer"]
    canvas["canvas"]
    panel["error panel"]
    comp -- "takeOps()" --> prev --> wasm --> canvas
    prev --> panel
  end
  plugin -- "page, fonts, style tables" --> page
  react --> comp
```

- **The page.** The plugin serves its own HTML: a full-window canvas and a hidden error panel.
  Fonts listed in the plugin options are served from the dev server.
- **Components** run in the browser's own JS engine and talk to the core through the same minimal
  DOM they use in the host.
- **Each frame** the preview takes the pending DOM batch, applies it to the WASM core, updates and
  draws. Pointer events on the canvas go to the core for hit testing and come back as DOM events.

## CSS as a virtual module

When a component imports a `.css` file, the plugin swaps it for a virtual module (its id does not
end in `.css`, so Vite's own CSS handling stays out). The module holds the compiled style table and
registers it under the file's path. In a build, the same tables end up inside `app.js`.

## Hot reload keeps state

- **CSS.** Saving a stylesheet recompiles only that module. The new table replaces the old one in
  the core with an `S` op; the node tree is untouched, so component state stays as it was.
- **Components.** The React plugin's Fast Refresh updates the changed components and keeps their
  state.

## Error panel

CSS lint errors and DOM batches rejected by the core show in a panel at the bottom of the page,
with the same `file:line:column: message` text as the terminal. A stylesheet with errors still
applies its valid rules, as it does in the native viewer with `ORION_CSS_ERRORS=report`. Fixing
the file clears its errors on the next hot update.

## Backends

The WASM core asks for WebGPU first and falls back to WebGL2 where WebGPU is missing. The console
logs which one is in use (`[orion] preview running on ...`). Either way, the pixels come from
the same renderer code the native viewer uses.

## Building the WASM core

`dev.sh build` compiles `orion-wasm` for `wasm32-unknown-unknown` and runs `wasm-bindgen` into
`packages/orion-preview/wasm`. That folder is generated and not committed. `wasm-bindgen-cli`
must match the `wasm-bindgen` version in `Cargo.lock`.
