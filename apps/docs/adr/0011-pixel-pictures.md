# 0011. Pixel pictures

- **Status:** Accepted
- **Date:** 2026-12-23

## Context

Games draw small pictures at several times their size. Orion always smooths them, so they come out
soft. A host that samples a piece of a sheet without care also shows a line of the neighbour piece
at its edge.

Plain nearest sampling is not enough: at a scale that is not whole, some texels come out one screen
pixel wider than others, and the picture shimmers when it moves.

## Decision

- The property is the browser's: `image-rendering: auto | pixelated`, inherited, `auto` by default.
  It is read by `<img>` and `border-image`. The linter refuses other values.
- `pixelated` means: each texel is a flat square, and only the screen pixel crossed by an edge
  mixes its two texels. It needs no second sampler: the linear one is moved to the middle of the
  texel, except half a screen pixel around its edges.

  ```wgsl
  let edge = floor(texel + 0.5);
  let sharp = edge + clamp((texel - edge) / max(fwidth(texel), vec2(1e-5)), vec2(-0.5), vec2(0.5));
  ```

- An image item carries the answer: `pixelated` in `DrawItem::Image` and in `OrionDrawItem`. It is a
  request: a host without a way to do it draws the picture smooth. The C interface goes up a version,
  and a host built for another one is refused with a message that says to build it again.
- Every host keeps its samples inside `source`, half a texel from its edge. The GPU renderer already
  does; the docs for hosts say so, and the C++ example does it.
- The canvas preview uses the GPU renderer. The DOM mode leaves the property to the browser.

## Consequences

- A screen written for a browser keeps its look, with no names of our own.
- Hosts with their own drawing need one flag per draw, or two sampler states.
- A picture drawn under its own size gains nothing from `pixelated`: browsers drop texels there.
- Tests: the style in the core, an item in the C interface, and one picture at 3 and 2.5 times its
  size in the GPU renderer, with a neighbour of another colour that must not appear.
