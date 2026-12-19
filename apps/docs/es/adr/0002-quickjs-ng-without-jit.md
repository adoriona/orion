# 0002. QuickJS-ng con rquickjs, sin JIT

- **Estado:** Aceptada
- **Fecha:** 2026-12-16

## Contexto

El código de la UI es JavaScript. Muchas plataformas prohíben o desaconsejan un JIT, así que el
motor tiene que ser lo bastante rápido como intérprete. También tiene que ser chico, arrancar
rápido, embeberse bien desde Rust y permitir un runtime aislado por UI, con su propio tope de
memoria. La sintaxis moderna no pesa en la elección: Vite la baja al construir.

## Decisión

Usar QuickJS-ng a través de los bindings de rquickjs, sin JIT. `orion-js` agrega lo que el código
de UI espera de una página: `setTimeout`, `setInterval`, `queueMicrotask`,
`requestAnimationFrame`, `performance.now` y `console`, todo movido por el reloj de frames del
host.

## Consecuencias

- Un runtime por UI, cada uno con su heap y un límite de memoria.
- Los timers y los frames de animación corren dentro de `update`, nunca en un hilo propio.
- Las APIs que el motor no trae (como `Intl` completo) no se pueden agregar desde el build.
- En la fase O2 se miden otros motores con nuestra UI real; si este no cumple el presupuesto por
  frame, se cambia. El resto de Orion solo ve `orion-js`.
- No hay bindings precompilados para Android: compilar para Android necesita bindgen y el NDK.
