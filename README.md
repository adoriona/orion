# Orion

Orion is an embeddable UI runtime with its own renderer, for building game and graphics app
interfaces with React, TypeScript and CSS.

It ships no browser engine. The core (Rust) keeps a small DOM, runs your UI code in QuickJS-ng,
lays it out with flexbox, and hands the host a display list to draw. A reference renderer on wgpu
is included, and the same core runs in the browser (WASM) as a live preview while you work.

**Status: O1, the first real UIs.** Expect everything to change.

## Getting started

You need Rust (stable, with the `wasm32-unknown-unknown` target), `wasm-bindgen-cli` matching the
`wasm-bindgen` version in `Cargo.lock`, Node 24, pnpm and Python 3.

```sh
packages/tooling/dev.sh setup
packages/tooling/dev.sh build
packages/tooling/dev.sh demo       # the counter example in a window
packages/tooling/dev.sh demo hud   # or inventory, settings
packages/tooling/dev.sh preview    # live preview: CSS edits apply in place, state is kept
packages/tooling/dev.sh check      # everything CI runs
```

## Layout

| Path                                          | What it is                                                                                                                                             |
| --------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `apps/demo`                                   | Runs a built UI natively, in a window or headless                                                                                                      |
| `apps/counter`                                | A small React counter                                                                                                                                  |
| `apps/gallery`, `apps/gallery-vue`            | One screen in React and in Vue: icon sheets, frames and tint                                                                                           |
| `apps/hud`, `apps/inventory`, `apps/settings` | React examples that talk to the demo's sample host                                                                                                     |
| `apps/docs`                                   | The documentation site                                                                                                                                 |
| `packages/orion-*`                            | Crates `orion-core`, `orion-js`, `orion-wgpu`, `orion-wasm`, `orion-capi`; npm `orion-dom`, `orion-react`, `orion-host`, `orion-vite`, `orion-preview` |
| `packages/fonts`                              | Fonts the examples bundle                                                                                                                              |
| `packages/tooling`                            | `dev.sh`, git hooks and repository checks                                                                                                              |

Each package has a README with its public files and a diagram. The docs cover the architecture,
the supported CSS, the conventions and the decision records.

## License

Apache-2.0. The example font (Noto Sans) is under the SIL Open Font License, see
`packages/fonts/OFL.txt`.
