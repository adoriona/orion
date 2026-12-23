# host-cpp

A headless C++17 host built on the C API (`orion.hpp`). It loads the shop example, keeps the coins
and stock on the C++ side, answers `shop.buy`, emits `shop.restocked`, clicks the first buy button
and checks the texts the UI shows. `--out` draws the display list with a small software rasterizer
(the same blending as the GPU renderer, within 1/255) and writes a PPM image. `dev.sh hosts`
builds it with g++ and runs it; `CMakeLists.txt` is there for projects that use CMake.

```bash
packages/tooling/dev.sh hosts
```

## Public files

- `src/main.cpp`: arguments, the scripted session and its expected texts.
- `src/shop_host.hpp`, `src/shop_host.cpp`: the game side of the shop.
- `src/canvas.hpp`, `src/canvas.cpp`: software rasterizer for the display list.
- `src/border.hpp`, `src/border.cpp`: the rounded box and its border, one side at a time.
- `src/placement.hpp`, `src/placement.cpp`: the pixels an item covers, turned or not.
- `src/json.hpp`: the few JSON pieces the example needs.
- `src/messages.hpp`: output texts.
- `CMakeLists.txt`: the same build for CMake users.

## Diagram

```mermaid
graph LR
  Main[main.cpp] --> Runtime[orion::Runtime]
  Main --> Shop[ShopHost]
  Main --> Canvas
  Shop -->|set_state, emit, reply| Runtime
  Runtime -->|commands| Shop
  Runtime -->|display list, glyph masks| Canvas
```
