# 0010. Spatial focus model

- **Status:** Accepted
- **Date:** 2026-12-20

## Context

Game screens are used with a gamepad more than with a mouse. Browsers move focus with Tab in
document order only, and each game engine invents its own directional navigation, often with
hand-written neighbour lists per screen. Orion needs one model that works on any screen without
extra markup, and that a web developer already understands.

## Decision

- Focus lives in the core, not in the UI's JS. Hosts send eight actions (`up`, `down`, `left`,
  `right`, `next`, `previous`, `activate`, `cancel`); the core moves focus and fires DOM events.
- Focusable is the browser's rule: interactive tags or `tabindex >= 0`, not disabled, rendered.
- Arrows pick the nearest focusable element ahead in that direction by box geometry: candidates
  whose box overlaps the current one across the direction win over the rest, then the smallest
  gap plus a penalty for no overlap plus a small weight for misalignment. No neighbour lists.
- `next` and `previous` walk document order and wrap, as Tab does.
- `activate` is a `click` and `cancel` a bubbling `cancel` event, so mouse code works with a pad.
- Action focus sets `:focus-visible` and pointer focus only `:focus`, as in browsers.
- Text fields keep the arrows for the caret while focused; hosts check `text_input_rect`.

## Consequences

- Every example works with only a pad, without per-screen code; `dev.sh scripts` checks it.
- Unusual layouts can still surprise the geometry; the UI can move focus itself with `focus()`.
  Explicit neighbour hints (like `nav-up`) can be added later if real screens need them.
- The same model serves keyboards, TV remotes and pads, and the browser preview behaves the same.
