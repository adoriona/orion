# Architecture decisions

Each record captures one decision: the context, what was decided and what follows from it.
Records are not edited once accepted; a later record can replace an earlier one.

| #                                            | Decision                                   | Status                  |
| -------------------------------------------- | ------------------------------------------ | ----------------------- |
| [0001](./0001-rust-core-with-c-api)          | Rust core with a C API                     | Accepted                |
| [0002](./0002-quickjs-ng-without-jit)        | QuickJS-ng through rquickjs, no JIT        | Accepted                |
| [0003](./0003-minimal-dom-react-first)       | A declared minimal DOM, React first        | Accepted                |
| [0004](./0004-styles-compiled-at-build-time) | Styles compiled at build time              | Accepted                |
| [0005](./0005-wasm-preview-on-canvas)        | WASM preview on a canvas                   | Accepted                |
| [0006](./0006-host-bridge-key-subscriptions) | Host bridge through key subscriptions      | Accepted                |
| [0007](./0007-community-ui-permissions)      | Three permission levels for community UIs  | Accepted, not built yet |
| [0008](./0008-repository-layout)             | Repository layout: `apps/` and `packages/` | Accepted                |
| [0009](./0009-host-bridge-protocol)          | Host bridge protocol and `host.d.ts`       | Accepted                |
| [0010](./0010-spatial-focus-model)           | Spatial focus model                        | Accepted                |
| [0011](./0011-pixel-pictures)                | Pixel pictures                             | Proposed                |

## New records

Copy this form into `adr/NNNN-short-title.md` and its Spanish twin under `es/adr/`:

```md
# NNNN. Title

- **Status:** Proposed
- **Date:** YYYY-MM-DD

## Context

## Decision

## Consequences
```
