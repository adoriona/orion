# @adoriona/orion-dom

The minimal DOM that framework adapters talk to. It keeps a tree of elements and text nodes, queues
every mutation as an op, and hands the queued ops to the core once per frame as one JSON batch. It
also routes pointer events from the core back to listeners. It has no dependencies; the core reads
it through the `__orionTakeOps` and `__orionDispatch` globals it installs on load.

## Public files

- `src/index.ts`: package entry; re-exports the API below and installs the bridge globals.
- `src/document.ts`: `document` (root element, `createElement`, `createTextNode`) and `ROOT_ID`.
- `src/element.ts`: `OrionElement`, children, attributes and event listeners.
- `src/text.ts`: `OrionText`, a text node.
- `src/node.ts`: `OrionNode`, the base of both node kinds.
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
  Text --> Queue
  Styles[style-sheets.ts] --> Queue
  Queue -- __orionTakeOps --> Core[Orion core]
  Core -- __orionDispatch --> Dispatch[dispatch.ts]
  Dispatch --> Element
```
