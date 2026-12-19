# Contributing

Thanks for taking a look. Orion is early, so expect things to move.

1. **Branch from `main`.** Open your pull request into `main`.
2. **Set up** once with `packages/tooling/dev.sh setup` (see [Setup](./getting-started/setup)).
3. **Follow the conventions** for [code](./conventions/code) and [commits](./conventions/commits).
4. **Run `packages/tooling/dev.sh check`** before pushing. It runs exactly what CI runs: lint,
   build, tests and a headless demo run.
5. **Update the docs** when behaviour changes, in both English and Spanish. Pages have the same
   file name in both languages: `apps/docs/<page>.md` and `apps/docs/es/<page>.md`.
6. **Squash** to one commit whose first line is also the pull request title.

## Bigger changes

For a change to the architecture (a new dependency in the core, a new op, a change to the CSS
subset or to the host API), open an issue first. If it is accepted, it gets an
[architecture decision record](./adr/).

## Reporting bugs

Open an issue on [GitHub](https://github.com/adoriona/orion/issues) with what you ran, what you
expected and what happened. A headless repro with `orion-demo --headless --shot` helps a lot.

## License

By contributing you agree that your work is released under the Apache-2.0 license.
