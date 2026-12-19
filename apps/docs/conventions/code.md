# Code conventions

The goal is code you can read without a guide: small files, clear names, and the explanations here
in the docs instead of in comments.

## Structure

- **One responsibility per file.** If a file does two things, split it.
- **Names say what a thing does.** No `manager`, `helper`, `util` or `misc` files.
- **No header comments** on files or functions. The docs explain the design. A rare one-line
  comment is fine when it says _why_ something non-obvious is done.
- **No magic strings or numbers.** Give them a named constant. Error and log messages are named
  constants in each package's `messages` module.

## Formatting

| Language                          | Indent   | Line width  | Tool                          |
| --------------------------------- | -------- | ----------- | ----------------------------- |
| Rust                              | 4 spaces | 100 columns | rustfmt with default settings |
| TypeScript, JavaScript, CSS, JSON | 2 spaces | 100 columns | Prettier                      |

`dev.sh format` fixes formatting; `dev.sh format --check` only reports. The pre-commit hook checks
the staged files.

## Limits

CI checks these with `dev.sh lint`:

| Measure              | Warning | Error |
| -------------------- | ------- | ----- |
| Lines per file       | 300     | 500   |
| Lines per function   | 40      | 80    |
| Cognitive complexity |         | 15    |
| Nesting depth        |         | 3     |

When a function hits a limit, split it by responsibility rather than by line count.

## Tests

Tests live in each package's `tests/` folder. `dev.sh test` runs the Rust and Node tests;
`dev.sh check` adds a headless run of the counter that clicks a button and checks the result.
