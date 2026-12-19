#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
counter_dist="apps/counter/dist"
wasm_target="wasm32-unknown-unknown"
hooks_dir="packages/tooling/hooks"
limits="packages/tooling/ci/limits.py"
smoke_run=(--headless --frames 120 --auto-click 10 --expect count=11)

usage() {
  cat <<USAGE
Usage: packages/tooling/dev.sh <command> [args]

  setup               install the JS dependencies and the git hooks
  setup-hooks         point git at $hooks_dir
  build               wasm preview core and the counter bundle
  format [--check]    rustfmt and Prettier
  lint                format check, clippy (native and wasm), oxlint, tsc, repository limits
  test                Rust and Node tests
  demo [args]         run the counter natively (orion-demo $counter_dist [args])
  preview             live preview of the counter
  docs                build the documentation site
  docs-dev            serve the documentation site
  check               everything CI runs: lint, build, test, a headless demo, docs
USAGE
}

setup_hooks() {
  git config core.hooksPath "$hooks_dir"
  echo "git hooks: $hooks_dir"
}

setup() {
  pnpm install --frozen-lockfile
  setup_hooks
}

build() {
  pnpm run build:wasm
  pnpm run build:counter
}

format() {
  if [[ "${1:-}" == "--check" ]]; then
    cargo fmt --all -- --check
    pnpm run format:check
  else
    cargo fmt --all
    pnpm run format
  fi
}

lint() {
  format --check
  cargo clippy --workspace --all-targets -- -D warnings
  cargo clippy -p orion-wasm --target "$wasm_target" -- -D warnings
  pnpm run lint
  pnpm run typecheck
  python3 "$limits"
}

test_all() {
  cargo test --workspace
  pnpm run test
}

demo() {
  cargo run -p orion-demo -- "$counter_dist" "$@"
}

check() {
  lint
  build
  test_all
  demo "${smoke_run[@]}"
  pnpm run docs
}

main() {
  local command="${1:-}"
  shift || true
  cd "$root"
  case "$command" in
    setup) setup ;;
    setup-hooks) setup_hooks ;;
    build) build ;;
    format) format "$@" ;;
    lint) lint ;;
    test) test_all ;;
    demo) demo "$@" ;;
    preview) pnpm run dev ;;
    docs) pnpm run docs ;;
    docs-dev) pnpm run docs:dev ;;
    check) check ;;
    *)
      usage
      [[ "$command" == "" || "$command" == "help" ]]
      ;;
  esac
}

main "$@"
