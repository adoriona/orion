# Hoja de ruta

Cada fase termina con una prueba que demuestra que funciona. No hay fechas fijas.

## O0. Esqueleto (terminada)

Repositorio, Cargo y CI, QuickJS-ng embebido, el núcleo dibujando cajas y texto desde un
componente de React con el demo en wgpu, y el prototipo de la vista previa (Vite y el núcleo WASM
sobre un canvas).

Prueba: un contador en React a 60 fps, con el CSS recargando en el canvas sin perder el estado.
Pasada en Linux.

**Pendiente: Android.** rquickjs no trae bindings precompilados para Android, así que el build
necesita bindgen y el NDK de Android. Esa preparación todavía no está hecha.

## O1. Primera UI real (hecha)

- Ejemplos genéricos completos: un inventario, un HUD, una pantalla de ajustes (`apps/inventory`,
  `apps/hud`, `apps/settings`).
- Módulos registrados por el host (un host de ejemplo en `apps/demo`, simulado en Rust y con mocks
  en la vista previa).
- Un modo de vista previa que renderiza con el DOM del navegador y datos del host simulados, para
  depurar.
- El [puente con el host](./architecture/host-bridge): suscripciones por clave, eventos, comandos
  y un `host.d.ts` generado ([ADR 0006](./adr/0006-host-bridge-key-subscriptions),
  [ADR 0009](./adr/0009-host-bridge-protocol)).

Prueba: el mismo ejemplo da los mismos errores de CSS en el navegador y en el demo. Pasó en Linux:
el HUD con una regla rota muestra las mismas líneas en la vista previa con canvas, la vista previa
con DOM y el visor nativo.

**Pendiente: las React DevTools en su versión standalone.** Pasan a O2.

## O2. Núcleo completo

- Display list retenida, shaping de texto y texto bidireccional, fuentes de respaldo.
- Adaptadores de Vue, Solid y Preact sobre el mismo DOM mínimo.
- La vista previa en WASM como modo por defecto.
- Las React DevTools en su versión standalone.
- Tests de captura headless, una primera tanda de benchmarks y la medición de otros motores JS.
- La versión 1 del contrato de CSS con su lint.

Prueba: tres pantallas de referencia medidas contra otros runtimes de UI, y el inventario también
escrito en Vue. Superada en Linux: el HUD, una lista de 500 filas y un menú en árabe y tailandés
están medidos en [Benchmarks](./architecture/benchmarks), y `apps/inventory-vue` coincide píxel a
píxel con el inventario en React.

**Pendiente: las React DevTools standalone** (la app standalone de DevTools es una descarga
aparte que necesita un OK) y los motores Hermes y quickjs-oxide en la
[medición de motores](./architecture/js-engines). Pasan a O3.

## O3. API en C y hosts de ejemplo (hecha)

- API en C 0.x con header de C++ (cbindgen más un wrapper fino,
  [ADR 0001](./adr/0001-rust-core-with-c-api)).
- Un host de ejemplo en C++ y otro en Rust, Android incluido.
- UIs de la comunidad aisladas: un runtime por UI, topes de memoria y de tiempo, permisos
  ([ADR 0007](./adr/0007-community-ui-permissions)) y versión de la API del host.

Prueba: dos hosts distintos sin tocar el núcleo. Desde aquí un proyecto externo puede adoptar
Orion. Superada en Linux: `apps/host-cpp` (C++17 sobre la [API de C](./architecture/c-api), con
rasterizador por software) y `apps/host-rust` (Rust, renderer de GPU) ejecutan la misma tienda como
UI de la comunidad en `dev.sh check`, y sus frames coinciden con un margen de 1/255. Ver
[Integrar Orion](./getting-started/embedding).

**Pendiente: Android** (la API en C necesita la compilación con el NDK anotada en O0), **las
React DevTools standalone, Hermes y quickjs-oxide** (descargas que necesitan un OK) y el bytecode
de QuickJS precompilado en los bundles. Pasan a O4.

## O4. Calidad de juego

Foco espacial con mando, táctil, teclado en pantalla en Android, animaciones y transiciones,
accesibilidad.

Prueba: los ejemplos se usan enteros solo con mando, y solo con táctil.

## O5. 1.0

DevTools e inspector, benchmarks publicados, documentación y una API estable con versionado
semántico.

Prueba: un proyecto que no es nuestro lo usa.
