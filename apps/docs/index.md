---
layout: home

hero:
  name: Orion
  tagline: Orion is an embeddable UI runtime with its own renderer, for building game and graphics app interfaces with React, TypeScript and CSS.
  actions:
    - theme: brand
      text: Set up
      link: /getting-started/setup
    - theme: alt
      text: How it works
      link: /architecture/overview
    - theme: alt
      text: GitHub
      link: https://github.com/adoriona/orion

features:
  - title: Not a browser
    details: Orion implements a validated subset of the web. Anything outside it is an error with a line number, never a silent no-op.
  - title: Its own pipeline
    details: A Rust core keeps a small DOM, computes styles and flexbox layout, places text and hands the host a display list.
  - title: Same pixels everywhere
    details: The live preview is the same core compiled to WASM, drawing with wgpu on a canvas.
---

## What it is

You write the interface the way you would for the web: React components in TypeScript and plain
CSS files. A Vite plugin bundles the components into one script and compiles the CSS into a typed
style table. At run time, Orion runs the script in QuickJS-ng, keeps the node tree, lays it out
and produces a list of rectangles and glyphs. The host draws that list with its own renderer, or
with the reference one built on wgpu.

There is no HTML engine and no system web view. Orion supports what game and tool interfaces
need, declares it, and rejects the rest at build time.

## Status

Orion is in phase **O0, the skeleton**: a React counter runs natively and in the live preview,
with CSS reloading in place. Everything may change. See the [roadmap](./roadmap).

On a desktop GPU, the per-frame UI work of the counter (JS, style, layout and paint) takes about
0.55 ms, and rendering about 0.2 ms.

## Project

- License: Apache-2.0. The bundled font, Noto Sans, is under the SIL Open Font License.
- Repository: [adoriona/orion](https://github.com/adoriona/orion), maintained by Rivarux and
  DevVago.
- npm packages are published under the `@adoriona/orion-*` scope.
