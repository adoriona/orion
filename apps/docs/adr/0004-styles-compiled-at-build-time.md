# 0004. Styles compiled at build time

- **Status:** Accepted
- **Date:** 2026-12-16

## Context

A CSS parser and cascade at run time cost time and memory on every device, and an unsupported
property that is silently ignored is a bug that only shows on screen. Orion only supports a
subset of CSS, so authors need to know right away when they step outside it.

## Decision

The Vite plugin compiles each stylesheet into a typed style table at build time: selectors split
into compounds, values typed and shorthands expanded. The core never parses CSS; it loads tables
through the `S` op. Anything outside the [supported subset](../architecture/css) is a build error
with its line and column.

## Consequences

- No CSS parser in the core, and no parsing cost at run time.
- The lint and the compiler are the same code, so they cannot disagree.
- The supported subset is public and enforced; new CSS features need both a compiler change and a
  core change.
- Style sheets cannot be built from strings at run time. Since contract 3 the `style` prop takes a
  short list of values that change while a screen runs (position, size, `opacity`, `transform`);
  the DOM package turns them into typed values, so the core still parses no CSS.
