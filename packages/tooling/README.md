# tooling

The repository's scripts. `dev.sh` is the single entry point for setup, builds, checks, the demo,
the preview and the docs; CI calls the same commands.

```sh
packages/tooling/dev.sh setup
packages/tooling/dev.sh check
```

## Public files

- `dev.sh`: every command, `dev.sh help` lists them
- `build-wasm.mjs`: builds `orion-wasm` into `packages/orion-preview/wasm`
- `hooks/pre-commit`, `hooks/commit-msg`, `hooks/policy.sh`: git hooks (`dev.sh setup-hooks`):
  formatting, forbidden paths and the commit message format
- `ci/limits.py`: repository limits (root entries, package READMEs, `src/`, file length, names)
