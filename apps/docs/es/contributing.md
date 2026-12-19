# Cómo contribuir

Gracias por pasar. Orion está en sus comienzos, así que las cosas todavía se mueven.

1. **Crea tu rama desde `main`** y abre el pull request hacia `main`.
2. **Prepara el entorno** una vez con `packages/tooling/dev.sh setup` (ver
   [Preparar el entorno](./getting-started/setup)).
3. **Sigue las convenciones** de [código](./conventions/code) y de [commits](./conventions/commits).
4. **Corre `packages/tooling/dev.sh check`** antes de subir. Hace exactamente lo mismo que CI:
   lint, build, tests y una corrida headless del demo.
5. **Actualiza la documentación** cuando cambia el comportamiento, en inglés y en español. Las
   páginas tienen el mismo nombre de archivo en los dos idiomas: `apps/docs/<página>.md` y
   `apps/docs/es/<página>.md`.
6. **Haz squash** a un solo commit cuya primera línea sea también el título del pull request.

## Cambios grandes

Para un cambio de arquitectura (una dependencia nueva en el núcleo, una op nueva, un cambio en el
subconjunto de CSS o en la API del host), abre primero un issue. Si se acepta, queda registrado en
un [registro de decisión](./adr/).

## Reportar errores

Abre un issue en [GitHub](https://github.com/adoriona/orion/issues) con lo que corriste, lo que
esperabas y lo que pasó. Una reproducción headless con `orion-demo --headless --shot` ayuda
mucho.

## Licencia

Al contribuir aceptas que tu trabajo se publique bajo la licencia Apache-2.0.
