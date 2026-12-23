# orion-core

The core of Orion: a small DOM, the style cascade over compiled style tables, flexbox layout
(Taffy), text placement, pointer hit testing and the display list a host draws. It never parses CSS
and never touches a GPU.

## Public files

- `src/lib.rs`: `Ui`, the document a host owns, and the crate's re-exports
- `src/ops.rs`: the op batches the JS side sends (create, text, insert, remove, attribute, style)
- `src/dom.rs`: nodes, their ids and the tree
- `src/style.rs`, `src/style/`: style tables (`StyleSheet`), selectors, the cascade and computed
  styles
- `src/layout.rs`, `src/layout/`: the Taffy tree that mirrors the DOM, the sizes of texts and images,
  and the boxes that come out
- `src/text.rs`, `src/text/`: fonts and their fallback chain, shaping, lines and glyph rasterising
- `src/query.rs`: what a host can ask about the document
- `src/input.rs`: pointer state, hit testing and the events it raises
- `src/stacking.rs`: where each box is on screen and in which order they pile up, for paint and hits
- `src/paint.rs`: the display list (`DisplayList`, `DrawItem`) and glyph uploads
- `src/messages.rs`, `src/error.rs`: error texts and `Error`

## Diagram

```mermaid
graph LR
  Ops[ops from JS] --> Dom[dom]
  Sheets[StyleSheet tables] --> Cascade[style cascade]
  Dom --> Cascade --> Layout[layout] --> Paint[paint] --> List[DisplayList]
  Text[text] --> Layout
  Text --> Paint
  Pointer[pointer input] --> Input[input] --> Events[UiEvent]
  Input --> Cascade
```
