# orion-host-rust

A minimal headless Rust host on `orion-js`, with no demo code. It runs the same shop session as
`apps/host-cpp` (its own shop state, `shop.buy`, `shop.restocked`, a click, text checks) and with
`--out` renders the final frame through `orion-wgpu` into a PNG. `dev.sh hosts` runs it.

```bash
cargo run -p orion-host-rust -- apps/shop/dist apps/shop/host.schema.json --out shop.png
```

## Public files

- `src/main.rs`: arguments, the scripted session and its expected texts.
- `src/shop.rs`: the game side of the shop.
- `src/render.rs`: one offscreen frame to PNG.
- `src/messages.rs`: output texts.

## Diagram

```mermaid
graph LR
  Main[main.rs] --> Runtime[orion_js::UiRuntime]
  Main --> Shop[shop.rs]
  Shop -->|set_state, emit, reply| Runtime
  Runtime -->|commands| Shop
  Main --> Render[render.rs] --> Wgpu[orion-wgpu]
```
