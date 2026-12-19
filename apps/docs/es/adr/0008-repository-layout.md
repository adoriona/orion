# 0008. Estructura del repositorio: apps/ y packages/

- **Estado:** Aceptada
- **Fecha:** 2026-12-19

## Contexto

Orion mezcla crates de Rust y paquetes de npm que cambian juntos: una op nueva toca el núcleo, el
DOM mínimo y muchas veces el compilador de CSS. El primer esqueleto armó carpetas por lenguaje y
por tipo (`crates/`, `examples/`, `scripts/`), y costaba distinguir lo que se ejecuta de lo que es
librería.

## Decisión

Rust y TypeScript siguen en un solo repositorio. Lo que se ejecuta va en `apps/` (`demo`,
`counter`, `docs`) y lo reutilizable plano en `packages/`: una carpeta por crate o paquete npm
(`packages/orion-*`, la carpeta se llama como el paquete) más `packages/fonts` y
`packages/tooling`. El manifiesto de la carpeta dice el lenguaje. Cada app y cada paquete tiene
exactamente un `src/`, sus tests en `tests/` y un README de forma fija. En la raíz solo queda
configuración. `packages/tooling/dev.sh` es el punto de entrada único para todas las tareas. Ver
[Estructura del repositorio](../architecture/repository-layout).

## Consecuencias

- Un pull request puede cambiar el núcleo y el lado JS a la vez.
- CI corre el mismo `dev.sh check` que corre quien contribuye en su máquina.
- Quien contribuye necesita las dos cadenas de herramientas, Rust y Node.
