# 0008. Repository layout: apps/ and packages/

- **Status:** Accepted
- **Date:** 2026-12-19

## Context

Orion mixes Rust crates and npm packages that change together: a new op touches the core, the
minimal DOM and often the CSS compiler. The first skeleton grew folders by language and by kind
(`crates/`, `examples/`, `scripts/`), which made it hard to tell runnable things from libraries.

## Decision

Keep Rust and TypeScript in one repository. Runnable things go under `apps/` (`demo`, `counter`,
`docs`), reusable things flat under `packages/`: one folder per crate or npm package
(`packages/orion-*`, the folder name is the package name) plus `packages/fonts` and
`packages/tooling`. The manifest in the folder says the language. Each app and package has exactly one `src/` and its
tests in `tests/`, and a README with a fixed form. The root holds only configuration.
`packages/tooling/dev.sh` is the single entry point for every task. See
[Repository layout](../architecture/repository-layout).

## Consequences

- One pull request can change the core and the JS side together.
- CI runs the same `dev.sh check` a contributor runs locally.
- Contributors need both toolchains, Rust and Node.
