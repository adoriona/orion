# Preparar el entorno

## Requisitos

- Rust estable, con el target `wasm32-unknown-unknown`:
  `rustup target add wasm32-unknown-unknown`
- `wasm-bindgen-cli` en la misma versión que `wasm-bindgen` en `Cargo.lock`:
  `cargo install wasm-bindgen-cli --version <versión de Cargo.lock>`
- Node 24
- pnpm

## Primera vez

Todo pasa por un solo script, `packages/tooling/dev.sh`. Desde la raíz del repositorio:

```sh
packages/tooling/dev.sh setup     # pnpm install y hooks de git
packages/tooling/dev.sh build     # núcleo WASM de la vista previa y todos los ejemplos
packages/tooling/dev.sh demo      # el contador en una ventana nativa
packages/tooling/dev.sh demo hud  # otro ejemplo: counter, hud, inventory, settings
packages/tooling/dev.sh preview   # el contador en la vista previa (servidor de Vite)
```

## Comandos

| Comando             | Qué hace                                                                                                                             |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------ |
| `setup`             | `pnpm install` e instala los hooks de git                                                                                            |
| `setup-hooks`       | Solo instala los hooks de git                                                                                                        |
| `build`             | Construye el núcleo WASM de la vista previa y todos los ejemplos de `apps/`                                                          |
| `format [--check]`  | `cargo fmt` y Prettier; con `--check` solo avisa                                                                                     |
| `lint`              | Formato, Clippy (nativo y `wasm32`), oxlint, `tsc` y límites de tamaño y complejidad                                                 |
| `test`              | `cargo test` y los tests de Node                                                                                                     |
| `demo [app] [args]` | Abre un ejemplo (o una carpeta de build) en el visor nativo y le pasa `args`                                                         |
| `preview [app]`     | Arranca el servidor de Vite sobre un ejemplo (el contador por defecto)                                                               |
| `docs`              | Construye este sitio                                                                                                                 |
| `docs-dev`          | Sirve este sitio con recarga en vivo                                                                                                 |
| `check`             | `lint`, `build`, archivos `host.d.ts` desactualizados, `test`, corridas headless de cada ejemplo y este sitio: lo mismo que corre CI |

Corre `check` antes de abrir un pull request.

## El visor nativo

`orion-demo` (en `apps/demo`) carga un build de UI, una carpeta `dist/` con `orion.json`,
`app.js` y las fuentes, y lo corre en una ventana o sin ella.

```sh
packages/tooling/dev.sh demo apps/counter/dist
packages/tooling/dev.sh demo apps/counter/dist --headless --frames 300 --shot out.png
```

| Opción                | Significado                                                                           |
| --------------------- | ------------------------------------------------------------------------------------- |
| `--headless`          | Sin ventana; dibuja fuera de pantalla                                                 |
| `--frames N`          | Sale después de N frames                                                              |
| `--auto-click N`      | Hace clic en el primer elemento `.primary` cada N frames                              |
| `--click CLASS`       | Hace clic en `.CLASS` en vez de `.primary`                                            |
| `--size WxH`          | Tamaño del viewport, 800x600 por defecto                                              |
| `--shot FILE`         | Guarda el último frame como PNG (headless)                                            |
| `--record DIR`        | Guarda cada frame como PNG (headless)                                                 |
| `--timings FILE`      | Guarda los tiempos de update/render de cada frame en CSV (headless)                   |
| `--scroll PX`         | Desplaza la caja bajo el centro del viewport PX en cada frame (headless)              |
| `--golden FILE`       | Falla si el último frame no coincide con el PNG; los diffs van a `target/golden-diff` |
| `--update-golden`     | Con `--golden`, escribe el PNG en vez de comparar                                     |
| `--expect CLASS=TEXT` | Falla si al salir el primer elemento `.CLASS` no dice `TEXT` (headless)               |
| `--expect-error TEXT` | Falla si ningún error de CSS de `orion.json` menciona `TEXT` (headless)               |

`dev.sh smoke` corre cada ejemplo en headless con su expectativa de texto y su imagen golden
(`apps/demo/tests/golden`); `dev.sh golden` reescribe esas imágenes después de un cambio visual
intencional.

La variable de entorno `WGPU_BACKEND` elige el backend de GPU en modo headless, por ejemplo
`WGPU_BACKEND=vulkan`. CI la usa con un driver de GPU por software.

El visor también corre un host de ejemplo (`apps/demo/host.schema.json`): un jugador, un reloj, un
inventario y ajustes, simulados en Rust. Los ejemplos hablan con él por el
[puente con el host](../architecture/host-bridge).

## Tu propia UI

El contador de `apps/counter` es el ejemplo completo más chico. Su configuración de Vite usa el
plugin de React y `@adoriona/orion-vite`:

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

La entrada monta un árbol de React en la raíz de Orion:

```tsx
import { createRoot } from "@adoriona/orion-react";
import { App } from "./App";

createRoot().render(<App />);
```

Los componentes importan su CSS como siempre (`import "./style.css"`) y usan `className`. La
prop `style` es para [valores que cambian mientras corre](../architecture/css#estilos-en-linea). `vite build`
escribe `dist/` y `vite` arranca la [vista previa](../architecture/preview).
