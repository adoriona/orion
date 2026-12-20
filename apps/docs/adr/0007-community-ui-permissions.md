# 0007. Three permission levels for community UIs

- **Status:** Accepted, built in O3 (see [Host bridge](../architecture/host-bridge#community-uis))
- **Date:** 2026-12-16

## Context

A host may let its community replace screens. Those UIs are untrusted code: they must not change
the application state behind the user's back, read other UIs' data, or take the host down.

## Decision

Each community UI declares the permissions it needs in its manifest:

| Permission         | Allows                                                           | On install         |
| ------------------ | ---------------------------------------------------------------- | ------------------ |
| `state:read`       | Read the state the host marks as public                          | Granted silently   |
| `command:ui`       | Commands that only move the interface: open a menu, switch a tab | Granted silently   |
| `command:gameplay` | Commands that change the session: use an item, buy something     | The player accepts |

Each community UI runs in its own JS runtime with memory and time limits. If it throws, runs out
of memory or hangs, Orion unloads it and the host falls back to its default screen. Network, file
access and evaluating strings as code are never available.

## Consequences

- Read-only and cosmetic UIs install without prompts.
- Anything that changes the session needs an explicit yes from the player.
- Distributing and installing community UIs stays the host's job.
- Planned for phase O3, with the C API.
