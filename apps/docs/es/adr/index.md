# Decisiones de arquitectura

Cada registro recoge una decisión: el contexto, lo que se decidió y lo que trae. Una vez
aceptado, un registro no se edita; uno posterior puede reemplazarlo.

| #                                            | Decisión                                          | Estado                  |
| -------------------------------------------- | ------------------------------------------------- | ----------------------- |
| [0001](./0001-rust-core-with-c-api)          | Núcleo en Rust con API en C                       | Aceptada                |
| [0002](./0002-quickjs-ng-without-jit)        | QuickJS-ng con rquickjs, sin JIT                  | Aceptada                |
| [0003](./0003-minimal-dom-react-first)       | DOM mínimo declarado, React primero               | Aceptada                |
| [0004](./0004-styles-compiled-at-build-time) | Estilos compilados al construir                   | Aceptada                |
| [0005](./0005-wasm-preview-on-canvas)        | Vista previa en WASM sobre canvas                 | Aceptada                |
| [0006](./0006-host-bridge-key-subscriptions) | Puente con el host por suscripciones por clave    | Aceptada                |
| [0007](./0007-community-ui-permissions)      | Tres niveles de permiso para UIs de la comunidad  | Aceptada, sin construir |
| [0008](./0008-repository-layout)             | Estructura del repositorio: `apps/` y `packages/` | Aceptada                |
| [0009](./0009-host-bridge-protocol)          | Protocolo del puente y `host.d.ts`                | Aceptada                |
| [0010](./0010-spatial-focus-model)           | Modelo de foco espacial                           | Aceptada                |
| [0011](./0011-pixel-pictures)                | Imágenes de píxeles                               | Propuesta               |

## Registros nuevos

Copia esta forma en `adr/NNNN-titulo-corto.md` y su gemelo en español en `es/adr/`:

```md
# NNNN. Título

- **Status:** Proposed
- **Date:** AAAA-MM-DD

## Context

## Decision

## Consequences
```

Las páginas en español traducen los encabezados; el nombre de archivo es el mismo en los dos
idiomas.
