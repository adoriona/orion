# Setup

## Requirements

- Rust stable, with the `wasm32-unknown-unknown` target:
  `rustup target add wasm32-unknown-unknown`
- `wasm-bindgen-cli` at the same version as `wasm-bindgen` in `Cargo.lock`:
  `cargo install wasm-bindgen-cli --version <version from Cargo.lock>`
- Node 24
- pnpm

## First run

Everything goes through one script, `packages/tooling/dev.sh`. From the repository root:

```sh
packages/tooling/dev.sh setup     # pnpm install and git hooks
packages/tooling/dev.sh build     # WASM preview core and the counter example
packages/tooling/dev.sh demo      # the counter in a native window
packages/tooling/dev.sh preview   # the counter in the live preview (Vite dev server)
```

## Commands

| Command            | What it does                                                                          |
| ------------------ | ------------------------------------------------------------------------------------- |
| `setup`            | `pnpm install` and installs the git hooks                                             |
| `setup-hooks`      | Installs only the git hooks                                                           |
| `build`            | Builds the WASM preview core and the counter example                                  |
| `format [--check]` | `cargo fmt` and Prettier; `--check` only reports                                      |
| `lint`             | Format check, Clippy (native and `wasm32`), oxlint, `tsc`, size and complexity limits |
| `test`             | `cargo test` and the Node tests                                                       |
| `demo [args]`      | Runs the native viewer, passing `args` through                                        |
| `preview`          | Starts the Vite dev server on the counter                                             |
| `docs`             | Builds this site                                                                      |
| `docs-dev`         | Serves this site with live reload                                                     |
| `check`            | `lint`, `build`, `test`, a headless demo run and this site: exactly what CI runs      |

Run `check` before opening a pull request.

## The native viewer

`orion-demo` (in `apps/demo`) loads a UI build, a `dist/` folder with `orion.json`, `app.js` and
the fonts, and runs it in a window or headless.

```sh
packages/tooling/dev.sh demo apps/counter/dist
packages/tooling/dev.sh demo apps/counter/dist --headless --frames 300 --shot out.png
```

| Option                | Meaning                                                                |
| --------------------- | ---------------------------------------------------------------------- |
| `--headless`          | No window; render offscreen                                            |
| `--frames N`          | Exit after N frames                                                    |
| `--auto-click N`      | Click the first `.primary` element every N frames                      |
| `--size WxH`          | Viewport size, 800x600 by default                                      |
| `--shot FILE`         | Save the last frame as PNG (headless)                                  |
| `--record DIR`        | Save every frame as PNG (headless)                                     |
| `--expect CLASS=TEXT` | Fail unless the first `.CLASS` element reads `TEXT` at exit (headless) |

The `WGPU_BACKEND` environment variable picks the GPU backend for headless runs, for example
`WGPU_BACKEND=vulkan`. CI uses it with a software GPU driver.

## Your own UI

The counter in `apps/counter` is the smallest complete example. Its Vite config uses the React
plugin and `@adoriona/orion-vite`:

```ts
import react from "@vitejs/plugin-react";
import orion from "@adoriona/orion-vite";
import { defineConfig } from "vite";

export default defineConfig({
  plugins: [
    react(),
    orion({
      entry: "src/main.tsx",
      fonts: ["../../packages/fonts/NotoSans-Regular.ttf"],
    }),
  ],
});
```

The entry mounts a React tree into the Orion root:

```tsx
import { createRoot } from "@adoriona/orion-react";
import { App } from "./App";

createRoot().render(<App />);
```

Components import their CSS as usual (`import "./style.css"`) and use `className`. Inline
`style` props are not supported; put styles in a CSS file. `vite build` writes `dist/`, and `vite`
starts the [live preview](../architecture/preview).
