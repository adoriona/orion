# Embedding Orion

How an application that is not part of this repository runs an Orion UI.

1. **Describe the host API.** Write a host schema: the state the UI may read, the events the host
   sends, the commands the UI may ask for ([Host bridge](../architecture/host-bridge)).
2. **Build the UI.** A Vite project with `@adoriona/orion-vite`, pointing `host` at the schema.
   `vite build` writes a bundle folder (`orion.json`, `app.js`, fonts). `apps/shop` is a small
   complete example.
3. **Link the runtime.**
   - Rust: depend on `orion-js` (runtime and bridge) and `orion-wgpu` if you draw with wgpu.
   - C or C++: link `liborion_capi` and include `orion.h` or `orion.hpp`
     ([C API](../architecture/c-api)).
4. **Run it each frame:** pass input and state changes, call update, answer commands, upload new
   glyph masks and draw the display list with your renderer.
5. **Community UIs (optional):** run untrusted bundles with limits and permissions, and ask the
   player before granting gameplay commands.

Two hosts in this repository do all of it and run in `dev.sh check`:

```bash
packages/tooling/dev.sh hosts
```

- `apps/host-cpp`: C++17 with a software rasterizer, built with plain g++ (a `CMakeLists.txt` is
  included).
- `apps/host-rust`: Rust with the GPU renderer.

Both run the shop as a community UI: the first purchase is refused until the player accepts the
`command:gameplay` permission.
