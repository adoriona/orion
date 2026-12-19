# Commits

## Message format

Orion follows [Conventional Commits 1.0.0](https://www.conventionalcommits.org/en/v1.0.0/):

```
type(scope): description
```

- `type` is one of `feat`, `fix`, `docs`, `refactor`, `test`, `chore`, `ci`, `build`, `perf`,
  `style`. Add `!` after the scope for a breaking change.
- `scope` is the package or area, for example `core`, `vite`, `preview`, `docs`.
- `description` is lowercase and imperative: "add grid layout", not "Added grid layout."
- The body is optional and short: a sentence or two on why, if the subject is not enough.

```
fix(core): keep hover state when a hovered node is removed
```

## Pull requests

- One squashed commit per pull request.
- The pull request title is that commit's first line.

## Hooks

`dev.sh setup` (or `dev.sh setup-hooks`) installs two git hooks from `packages/tooling/hooks/`:

- **pre-commit** checks the format of staged files and refuses scratch paths such as `_work/`,
  local assistant folders and log files.
- **commit-msg** rejects co-author trailers and lines added by code generators or AI assistants.
