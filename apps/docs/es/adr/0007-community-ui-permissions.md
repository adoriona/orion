# 0007. Tres niveles de permiso para UIs de la comunidad

- **Estado:** Aceptada, construida en O3 (ver [Puente con el host](../architecture/host-bridge#uis-de-la-comunidad))
- **Fecha:** 2026-12-16

## Contexto

Un host puede dejar que su comunidad reemplace pantallas. Esas UIs son código no confiable: no
deben cambiar el estado de la aplicación a espaldas del usuario, leer datos de otras UIs ni tumbar
al host.

## Decisión

Cada UI de la comunidad declara en su manifiesto los permisos que necesita:

| Permiso            | Permite                                                                 | Al instalar          |
| ------------------ | ----------------------------------------------------------------------- | -------------------- |
| `state:read`       | Leer el estado que el host marca como público                           | Se concede sin aviso |
| `command:ui`       | Comandos que solo mueven la interfaz: abrir un menú, cambiar de pestaña | Se concede sin aviso |
| `command:gameplay` | Comandos que cambian la partida: usar un objeto, comprar algo           | El jugador lo acepta |

Cada UI de la comunidad corre en su propio runtime JS con topes de memoria y de tiempo. Si lanza
un error, se queda sin memoria o se cuelga, Orion la descarga y el host vuelve a su pantalla por
defecto. Red, archivos y evaluar strings como código no están disponibles nunca.

## Consecuencias

- Las UIs de solo lectura o solo visuales se instalan sin preguntas.
- Todo lo que cambia la partida necesita un sí explícito del jugador.
- Distribuir e instalar UIs de la comunidad sigue siendo trabajo del host.
- Previsto para la fase O3, junto con la API en C.
