# 0003. A declared minimal DOM, React first

- **Status:** Accepted
- **Date:** 2026-12-16

## Context

People want to write UIs with the frameworks they know. Each framework talks to the page through
the DOM, but implementing the whole DOM would turn Orion into a browser, and a DOM that grows on
demand tends to end up as one anyway.

## Decision

Orion exposes a small, declared DOM (`@adoriona/orion-dom`): elements and text nodes,
`insertBefore`, `removeChild`, attributes, `textContent`, and event listeners with bubbling.
Every mutation is queued and sent to the core once per frame as one batch. Frameworks plug in
through adapters on top of it. React comes first (`@adoriona/orion-react`, on
`react-reconciler`); Vue, Solid and Preact come later through the same DOM.

Every core feature must work with React plus at least one other framework.

## Consequences

- The DOM surface is small and documented; anything outside it fails clearly in development.
- The second framework keeps the DOM honest: features cannot depend on React internals.
- Framework-specific helpers live in their adapter, not in the core.
