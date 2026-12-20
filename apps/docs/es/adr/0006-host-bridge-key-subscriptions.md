# 0006. Puente con el host por suscripciones por clave

- **Estado:** Aceptada (construida en O1, ver [0009](./0009-host-bridge-protocol))
- **Fecha:** 2026-12-16

## Contexto

El estado de la aplicación es del host; la UI lo lee y pide acciones. Mandar una foto completa
del estado en cada frame obliga a comparar todo en cada frame, y eso no entra en un presupuesto de
alrededor de un milisegundo en móviles sin JIT.

## Decisión

El host declara módulos con un esquema: claves de estado tipadas, eventos y comandos. Publica solo
lo que cambió (`set("player.hp", 42)`). Orion agrupa los cambios y, al empezar `update`, despierta
solo a los componentes suscritos a esas claves. Las listas largas se publican elemento por
elemento. Los eventos se encolan y se entregan en orden. Los comandos devuelven una promesa que el
host resuelve en un frame posterior. Los valores son datos tipo JSON y handles de textura, nunca
funciones ni punteros del host. La UI nunca llama al host de forma síncrona en mitad de un frame.

## Consecuencias

- Una UI sin cambios no corre nada de JS.
- Del esquema salen las declaraciones de TypeScript de la API del host y la base de los datos
  simulados de la vista previa.
- Los comandos se validan contra el esquema: uno desconocido es error en desarrollo y se rechaza
  en ejecución.
- Previsto para la fase O1.
