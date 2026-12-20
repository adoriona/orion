#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
default_example="counter"
wasm_target="wasm32-unknown-unknown"
hooks_dir="packages/tooling/hooks"
limits="packages/tooling/ci/limits.py"
host_types="apps/*/src/host.d.ts"
smoke_frames=120
golden_dir="apps/demo/tests/golden"
smoke_runs=(
  "counter|10|count=11"
  "counter-solid|10|count=11"
  "counter-preact|10|count=11"
  "hud|60|toast=Rested, HP 120"
  "inventory|60|message=Used Small potion (+0)"
  "inventory-vue|60|message=Used Small potion (+0)"
  "settings|30|volume=100"
  "menu|50|title=Main menu"
  "list|60|status=Selected: Iron sword #1|row"
)

usage() {
  cat <<USAGE
Usage: packages/tooling/dev.sh <command> [args]

  setup               install the JS dependencies and the git hooks
  setup-hooks         point git at $hooks_dir
  build               wasm preview core and every example bundle (apps/<example>/dist)
  format [--check]    rustfmt and Prettier
  lint                format check, clippy (native and wasm), oxlint, tsc, repository limits
  test                Rust and Node tests
  demo [example] [args]  run an example (or a build folder) natively in orion-demo
  preview [example]   live preview of an example (default $default_example)
  smoke               headless demos: text expectations and golden images
  golden              rewrite the golden images ($golden_dir) from the headless demos
  docs                build the documentation site
  docs-dev            serve the documentation site
  check               everything CI runs: lint, build, stale host types, test, headless demos and golden images, docs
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
  pnpm run build:examples
}

check_host_types() {
  git diff --exit-code -- "$host_types"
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

example_name() {
  if [[ "${1:-}" == "" || "${1:-}" == -* ]]; then echo "$default_example"; else echo "$1"; fi
}

demo() {
  local dist="apps/$default_example/dist"
  if [[ "${1:-}" == */* ]]; then
    dist="$1"
    shift
  elif [[ "${1:-}" != "" && "${1:-}" != -* ]]; then
    dist="apps/$1/dist"
    shift
  fi
  cargo run -p orion-demo -- "$dist" "$@"
}

preview() {
  pnpm --filter "@adoriona/orion-example-$(example_name "${1:-}")" dev
}

smoke() {
  local update="${1:-}" run example click expect class
  for run in "${smoke_runs[@]}"; do
    IFS="|" read -r example click expect class <<<"$run"
    demo "$example" --headless --frames "$smoke_frames" --auto-click "$click" --expect "$expect" \
      ${class:+--click "$class"} --golden "$golden_dir/$example.png" ${update:+--update-golden}
  done
}

check() {
  lint
  build
  check_host_types
  test_all
  smoke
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
    preview) preview "$@" ;;
    smoke) smoke ;;
    golden) smoke update ;;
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
