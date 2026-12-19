# orion-capi

The C API hosts link against. At this stage it only reports the version; the full API comes with
the native hosts.

## Public files

- `src/lib.rs`: `orion_version`

## Diagram

```mermaid
graph LR
  Host[C or C++ host] -->|orion_*| CApi[orion-capi] --> Js[orion-js] --> Core[orion-core]
```
