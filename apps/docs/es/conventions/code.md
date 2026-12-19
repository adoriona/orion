# Convenciones de código

La idea es un código que se lea sin guía: archivos chicos, nombres claros, y las explicaciones
aquí en la documentación en vez de en comentarios.

## Estructura

- **Una responsabilidad por archivo.** Si un archivo hace dos cosas, se divide.
- **Los nombres dicen lo que hace cada cosa.** Nada de archivos `manager`, `helper`, `util` o
  `misc`.
- **Sin comentarios de cabecera** en archivos ni funciones. La documentación explica el diseño.
  Vale, muy de vez en cuando, una línea que diga _por qué_ se hace algo que no es obvio.
- **Sin strings ni números mágicos.** Van en una constante con nombre. Los mensajes de error y de
  log son constantes con nombre en el módulo `messages` de cada paquete.

## Formato

| Lenguaje                          | Sangría    | Ancho de línea | Herramienta                              |
| --------------------------------- | ---------- | -------------- | ---------------------------------------- |
| Rust                              | 4 espacios | 100 columnas   | rustfmt con la configuración por defecto |
| TypeScript, JavaScript, CSS, JSON | 2 espacios | 100 columnas   | Prettier                                 |

`dev.sh format` arregla el formato; `dev.sh format --check` solo avisa. El hook de pre-commit
revisa los archivos en stage.

## Límites

CI los revisa con `dev.sh lint`:

| Medida                     | Aviso | Error |
| -------------------------- | ----- | ----- |
| Líneas por archivo         | 300   | 500   |
| Líneas por función         | 40    | 80    |
| Complejidad cognitiva      |       | 15    |
| Profundidad de anidamiento |       | 3     |

Cuando una función llega a un límite, divídela por responsabilidad, no por cantidad de líneas.

## Tests

Los tests viven en la carpeta `tests/` de cada paquete. `dev.sh test` corre los de Rust y los de
Node; `dev.sh check` suma una corrida headless del contador que hace clic en un botón y revisa el
resultado.
