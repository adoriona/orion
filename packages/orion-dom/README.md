# @adoriona/orion-dom

The minimal DOM that framework adapters talk to. It keeps a tree of elements and text nodes, queues
every mutation as an op, and hands the queued ops to the core once per frame as one JSON batch. It
also routes pointer events from the core back to listeners. It has no dependencies; the core reads
it through the `__orionTakeOps` and `__orionDispatch` globals it installs on load. Every adapter
(React, Vue, Solid, Preact; see [frameworks](../../apps/docs/architecture/frameworks.md)) uses the
same small surface: `createElement`, `createElementNS` and `createTextNode` on `document`,
`insertBefore`, `appendChild`, `removeChild`, `remove`, attributes, `style`, listeners (called with the
element as `this`), `textContent`, `data`/`nodeValue`, the sibling links and `ownerDocument`. A
text node created empty (a framework anchor or placeholder) stays out of the core until it gets
text, so it never becomes a layout item.

## Public files

- `src/index.ts`: package entry; re-exports the API below and installs the bridge globals.
- `src/document.ts`: `document` (root element, `createElement`, `createElementNS`,
  `createTextNode`), the `OrionDocument` type and `ROOT_ID`.
- `src/element.ts`: `OrionElement`, children, attributes and event listeners.
- `src/inline-style.ts`: `ElementStyle`, the position, size, opacity and transform an element gets from
  code ([inline styles](../../apps/docs/architecture/css.md#inline-styles)).
- `src/text.ts`: `OrionText`, a text node; created empty, it waits for text before the core sees it.
- `src/node.ts`: `OrionNode`, the base of both node kinds (`ownerDocument`, `remove`).
- `src/dispatch.ts`: `dispatch` (core to listeners) and `setEventWrapper` for adapters.
- `src/style-sheets.ts`: `setStyleSheet`, registers a compiled style table.
- `src/op-queue.ts`: `takeOps`, drains the queued ops as one JSON batch.
- `src/event-types.ts`: `OrionEvent` and the listener types.
- `src/bridge.ts`: names of the globals shared with the core and the Vite plugin.
- `src/op-codes.ts`: the op codes the core understands.

## Diagram

```mermaid
graph LR
  Adapter[framework adapter] --> Document[document.ts]
  Document --> Element[element.ts]
  Document --> Text[text.ts]
  Element --> Queue[op-queue.ts]
  Element --> Inline[inline-style.ts]
  Inline --> Values[style-values.ts]
  Values --> Transforms[transform-values.ts]
  Text --> Queue
  Styles[style-sheets.ts] --> Queue
  Queue -- __orionTakeOps --> Core[Orion core]
  Core -- __orionDispatch --> Dispatch[dispatch.ts]
  Dispatch --> Element
```
