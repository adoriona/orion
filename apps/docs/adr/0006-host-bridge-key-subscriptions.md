# 0006. Host bridge through key subscriptions

- **Status:** Accepted (built in O1, see [0009](./0009-host-bridge-protocol))
- **Date:** 2026-12-16

## Context

The host owns the application state; the UI reads it and asks for actions. Sending a full
snapshot every frame forces a comparison of everything every frame, which does not fit a budget
of about a millisecond on mobile without a JIT.

## Decision

The host declares modules with a schema: typed state keys, events and commands. It publishes only
what changed (`set("player.hp", 42)`). Orion groups the changes and, at the start of `update`,
wakes only the components subscribed to those keys. Long lists are published per item. Events are
queued and delivered in order. Commands return a promise that the host resolves on a later frame.
Values are JSON-like data and texture handles, never functions or host pointers. The UI never
calls the host synchronously in the middle of a frame.

## Consequences

- A UI with no changes runs no JS at all.
- The schema produces the TypeScript declarations for the host API and the base for preview mocks.
- Commands are validated against the schema: unknown ones are errors in development and rejected
  at run time.
- Planned for phase O1.
