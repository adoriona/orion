# orion-wgpu

The reference renderer: draws an `orion-core` display list with wgpu (rounded boxes, borders and
glyphs from a texture atlas), into a window surface or an offscreen texture.

## Public files

- `src/lib.rs`: the crate's re-exports
- `src/renderer.rs`: `Renderer`, which prepares a display list and draws it in a render pass
- `src/offscreen.rs`: `Offscreen`, a texture to render into and read back as RGBA
- `src/format.rs`: `preferred_format`, the surface format to pick
- `src/instance.rs`, `src/pipeline.rs`, `src/shader.wgsl`: per-item instances and the pipeline
- `src/atlas.rs`: the glyph atlas
- `src/labels.rs`: GPU object labels

## Diagram

```mermaid
graph LR
  List[DisplayList] --> Instances[instance] --> Renderer
  Glyphs[GlyphUpload] --> Atlas[atlas] --> Renderer
  Renderer --> Pipeline[pipeline + shader] --> Target[surface or Offscreen]
```
