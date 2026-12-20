# Integrar Orion

Cómo una aplicación que no está en este repositorio ejecuta una UI de Orion.

1. **Describe la API del host.** Escribe un esquema del host: el estado que la UI puede leer, los
   eventos que envía el host y los comandos que la UI puede pedir
   ([Puente con el host](../architecture/host-bridge)).
2. **Compila la UI.** Un proyecto de Vite con `@adoriona/orion-vite`, con `host` apuntando al
   esquema. `vite build` escribe una carpeta de bundle (`orion.json`, `app.js`, fuentes).
   `apps/shop` es un ejemplo pequeño y completo.
3. **Enlaza el runtime.**
   - Rust: depende de `orion-js` (runtime y puente) y de `orion-wgpu` si pintas con wgpu.
   - C o C++: enlaza `liborion_capi` e incluye `orion.h` u `orion.hpp`
     ([API de C](../architecture/c-api)).
4. **Ejecútala en cada frame:** pasa la entrada y los cambios de estado, llama a update, responde
   los comandos, sube las máscaras de glifo nuevas y pinta la lista de dibujo con tu renderer.
5. **UIs de la comunidad (opcional):** ejecuta los bundles no confiables con límites y permisos, y
   pregunta al jugador antes de conceder comandos de juego.

Dos hosts de este repositorio lo hacen todo y corren en `dev.sh check`:

```bash
packages/tooling/dev.sh hosts
```

- `apps/host-cpp`: C++17 con un rasterizador por software, compilado con g++ a secas (incluye un
  `CMakeLists.txt`).
- `apps/host-rust`: Rust con el renderer de GPU.

Los dos ejecutan la tienda como UI de la comunidad: la primera compra se rechaza hasta que el
jugador acepta el permiso `command:gameplay`.
