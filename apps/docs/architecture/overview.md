# Architecture overview

Orion has two halves. At build time, Vite turns your components and CSS into a bundle. At run
time, a Rust core runs that bundle and produces a display list for the host to draw.

## Layers

```mermaid
flowchart TB
  subgraph build["Build time (Node)"]
    src["Components (TSX) and CSS"]
    vite["@adoriona/orion-vite<br/>bundle + CSS compiler and lint"]
    dist["dist/: app.js, orion.json, fonts"]
    src --> vite --> dist
  end

  subgraph runtime["Run time (inside the host)"]
    react["@adoriona/orion-react<br/>react-reconciler"]
    dom["@adoriona/orion-dom<br/>minimal DOM, op queue"]
    js["orion-js<br/>QuickJS-ng through rquickjs"]
    core["orion-core<br/>DOM, style, layout, text, paint, input"]
    list["Display list"]
    renderer["Renderer<br/>orion-wgpu or the host's own"]
    react --> dom
    dom -- "ops (JSON)" --> js
    js --> core
    core --> list --> renderer
  end

  dist --> js
  host["Host: window, clock, input"] --> js
```

| Piece           | Language   | Role                                                                                                                                    |
| --------------- | ---------- | --------------------------------------------------------------------------------------------------------------------------------------- |
| `orion-core`    | Rust       | Node tree, style cascade, layout with Taffy, text with fontdue, paint into a display list, hit testing. No GPU and no operating system. |
| `orion-js`      | Rust       | QuickJS-ng runtime through rquickjs: timers, `requestAnimationFrame`, `console`, and the bridge that carries DOM batches into the core. |
| `orion-wgpu`    | Rust       | Reference renderer: instanced rectangles drawn with signed distance fields, and a glyph atlas.                                          |
| `orion-wasm`    | Rust       | The preview build: core and renderer drawing on a `<canvas>` with WebGPU, or WebGL2 where WebGPU is missing.                            |
| `orion-capi`    | Rust       | C API for hosts (`orion.h`, `orion.hpp`), see [C API](./c-api).                                                                         |
| `orion-dom`     | TypeScript | The minimal DOM that frameworks see. Queues every mutation.                                                                             |
| `orion-react`   | TypeScript | React 19 renderer on `react-reconciler` 0.34.                                                                                           |
| `orion-vite`    | TypeScript | Vite plugin: CSS compiler and lint, preview server, `dist/` bundle.                                                                     |
| `orion-host`    | TypeScript | The UI side of the host bridge: state subscriptions, events, commands, and mocks for the preview.                                       |
| `orion-preview` | TypeScript | Browser side of the live preview.                                                                                                       |

## One frame

The host owns the loop. Each frame it calls `UiRuntime::update(now)`, then draws.

```mermaid
sequenceDiagram
  participant H as Host
  participant J as orion-js (QuickJS-ng)
  participant C as orion-core
  participant R as Renderer
  H->>J: tick(now): timers, then requestAnimationFrame callbacks
  J->>J: React commits into the minimal DOM (ops queued)
  H->>J: takeOps()
  J-->>H: one JSON batch, or nothing
  H->>C: apply(batch)
  H->>C: update(): style, layout, paint (only what is dirty)
  C-->>H: display list (rects and glyphs) + new glyph bitmaps
  H->>R: upload glyphs, draw the list
```

1. **tick.** The JS clock moves to `now`. Due timers run (with a cap per frame, so a timer that
   keeps rescheduling itself at 0 ms cannot stall the frame), then the animation frame callbacks.
2. **takeOps.** Every DOM mutation since the last frame leaves JS as one JSON array. Changed style
   sheets go first.
3. **apply.** The core applies the batch in order and marks styles, layout and paint dirty.
4. **update.** Only dirty work runs. Nothing changed means no style, no layout and no paint.
   Each node carries flags (restyle, layout style, children, text) set by the ops and by
   `:hover`/`:active` changes; restyle visits only flagged nodes and their children when an
   inherited value changed, and the layout tree resyncs only flagged nodes, so Taffy reuses the
   cached layout of everything else. A click on the 500-row list (`apps/list`, memoised rows)
   costs about 5.8 ms for the whole frame, JS handler included, instead of 37 ms with a full
   restyle and relayout.
5. **display list.** A flat list of rounded, bordered rectangles and glyph quads, in physical
   pixels, plus any glyph bitmaps the host has not seen yet.
6. **renderer.** The host draws the list. `orion-wgpu` does it in one instanced draw call.

## Ops wire format

| op  | arguments                     | meaning                                |
| --- | ----------------------------- | -------------------------------------- |
| `c` | id, tag                       | createElement                          |
| `t` | id, text                      | createTextNode                         |
| `i` | parent, child, before or null | insertBefore / appendChild             |
| `r` | parent, child                 | removeChild (frees the subtree)        |
| `a` | id, name, value               | setAttribute                           |
| `x` | id, name                      | removeAttribute                        |
| `s` | id, text                      | nodeValue / textContent of a text node |
| `S` | key, table                    | replace the style sheet `key`          |

Node ids are chosen on the JS side. The root has the fixed id `0`, so JS can address it without a
handshake. Example batch:

```json
[
  ["c", 1, "div"],
  ["a", 1, "class", "panel"],
  ["t", 2, "Hello"],
  ["i", 1, 2, null],
  ["i", 0, 1, null]
]
```

## Events

Input goes the other way. The host passes pointer moves, presses and releases to the core, which hit
tests the laid-out tree and updates `:hover` and `:active`. The resulting events (`pointerenter`,
`pointerleave`, `pointerdown`, `pointerup`, `click`) go back into JS through
`dispatch(id, type, x, y)`. Bubbling happens in JS, along `parentNode`, so `stopPropagation` and
`preventDefault` behave as expected; `pointerenter` and `pointerleave` do not bubble. React handlers
such as `onClick` and `onPointerEnter` map onto those events.

## Measurements

At O0, on a desktop GPU, the counter costs about 0.55 ms per frame for JS, style, layout and
paint together, and about 0.2 ms to render.
