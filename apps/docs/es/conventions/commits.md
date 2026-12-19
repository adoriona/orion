# Commits

## Formato del mensaje

Orion sigue [Conventional Commits 1.0.0](https://www.conventionalcommits.org/es/v1.0.0/):

```
type(scope): description
```

- `type` es uno de `feat`, `fix`, `docs`, `refactor`, `test`, `chore`, `ci`, `build`, `perf`,
  `style`. Un `!` después del scope marca un cambio incompatible.
- `scope` es el paquete o el área, por ejemplo `core`, `vite`, `preview`, `docs`.
- `description` va en minúscula y en imperativo, en inglés: "add grid layout", no
  "Added grid layout."
- El cuerpo es opcional y corto: una o dos frases con el porqué, si el asunto no alcanza.

```
fix(core): keep hover state when a hovered node is removed
```

## Pull requests

- Un solo commit (squash) por pull request.
- El título del pull request es la primera línea de ese commit.

## Hooks

`dev.sh setup` (o `dev.sh setup-hooks`) instala dos hooks de git desde `packages/tooling/hooks/`:

- **pre-commit** revisa el formato de los archivos en stage y rechaza rutas de trabajo temporal
  como `_work/`, carpetas locales de asistentes y archivos de log.
- **commit-msg** rechaza los trailers de coautoría y las líneas que agregan generadores de código
  o asistentes de IA.
