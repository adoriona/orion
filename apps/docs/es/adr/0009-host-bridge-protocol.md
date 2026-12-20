# 0009. Protocolo del puente con el host y `host.d.ts` generado

- **Estado:** Aceptada
- **Fecha:** 2026-12-19

## Contexto

El [ADR 0006](./0006-host-bridge-key-subscriptions) eligió las suscripciones por clave. Para
construirlo hace falta un formato concreto entre el runtime del host y el JS de la UI, un lugar
para los tipos generados y una forma de correr una UI en el navegador sin su host.

## Decisión

- El entorno de la UI instala un global, `__orionHostCommand(id, name, argsJson)`;
  `@adoriona/orion-host` instala `__orionHostDeliver(batchJson)`. Un lote es
  `{"s": {clave: valor}, "e": [[nombre, payload]], "r": [[id, ok, valor]]}`.
- El runtime nativo valida todo contra el esquema en Rust y entrega un solo lote al empezar
  `update`. La vista previa del navegador hace lo mismo en TypeScript con mocks.
- El archivo generado se llama `host.d.ts` y la API usa la palabra host en todas partes
  (`HostState`, `useHostState`). Orion sirve tanto a juegos como a aplicaciones, y quien está del
  otro lado del puente siempre es el host que integra Orion.
- El plugin de Vite genera `host.d.ts` en el `src/` de la UI y se commitea.

## Consecuencias

- La UI recibe como mucho un string JSON por frame, y ninguno si nada cambió.
- El mismo esquema alimenta la validación en Rust, la de los mocks y los tipos de TypeScript, así
  que los tres no pueden discrepar.
- Los cambios de tipos se ven en los diffs; `dev.sh check` detecta un cambio de esquema sin tipos
  nuevos.
- Faltan los handles de textura y las actualizaciones de listas por elemento del ADR 0006.
