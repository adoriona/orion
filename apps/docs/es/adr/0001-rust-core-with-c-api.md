# 0001. Núcleo en Rust con API en C

- **Estado:** Aceptada
- **Fecha:** 2026-12-16

## Contexto

El núcleo interpreta estilos, calcula el layout, mide texto y corre código que puede venir de
gente que el host no controla. Tiene que compilar para escritorio y móviles, y los hosts suelen
estar escritos en C++. Rust ya tiene piezas nativas y mantenidas para casi todo: Taffy para el
layout, fontdue y otros crates para el texto, wgpu para un renderer de referencia y rquickjs para
el motor JS.

## Decisión

El núcleo se escribe en Rust. Los hosts hablan con él a través de una API en C, con un header
generado por cbindgen y un wrapper fino de C++ encima. `orion-capi` contiene esa superficie; hasta
la fase O3 es un esqueleto que solo informa la versión.

## Consecuencias

- Seguridad de memoria en las partes que manejan contenido no confiable.
- Cargo compila para móviles sin un sistema de build distinto por plataforma.
- Los hosts en C++ suman Cargo a su build y cruzan una frontera en C.
- Las plataformas sin target oficial de Rust exigen trabajo extra a quien publique ahí.
- La API en C es la única superficie estable; los tipos de Rust dentro del núcleo pueden cambiar
  con libertad.
