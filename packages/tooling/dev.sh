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
shop_dist="apps/shop/dist"
shop_schema="apps/shop/host.schema.json"
host_cpp_dir="target/host-cpp"
host_cpp_flags=(-std=c++17 -O2 -Wall -Wextra -Werror -I packages/orion-capi/include)
host_cpp_libs=(target/debug/liborion_capi.a -lpthread -ldl -lm)
smoke_runs=(
  "counter|10|count=11"
  "counter-solid|10|count=11"
  "counter-preact|10|count=11"
  "hud|60|toast=Rested, HP 120"
  "inventory|60|message=Used Small potion (+0)"
  "inventory-vue|60|message=Used Small potion (+0)"
  "settings|30|volume=100"
  "menu|50|title=Main menu"
  "gallery|50|material=Copper"
  "gallery-vue|50|material=Copper"
  "list|60|status=Selected: Iron sword #1|row"
)
list_down15="down,down,down,down,down,down,down,down,down,down,down,down,down,down,down"
script_runs=(
  "counter|80|10|down,right,activate,activate,activate|count=3"
  "counter-solid|60|10|down,right,activate|count=1"
  "counter-preact|60|10|down,right,activate|count=1"
  "hud|60|10|activate,activate|toast=Rested, HP 120"
  "inventory|100|10|down,activate,right,right,right,activate|message=Used Small potion (+0)"
  "inventory-vue|100|10|down,activate,right,right,right,activate|message=Used Small potion (+0)"
  "settings|100|10|down,down,activate,activate,activate|volume=100"
  "menu|60|10|down,activate,activate|title=Main menu"
  "gallery|80|10|right,right,right,activate|name=Silver coin of the old workshop"
  "gallery|60|10|right,left,activate|name=Silver key of the old workshop"
  "gallery-vue|80|10|right,right,right,activate|name=Silver coin of the old workshop"
  "gallery-vue|60|10|right,left,activate|name=Silver key of the old workshop"
  "list|200|10|$list_down15,activate|status=Selected: Iron sword #15"
  "counter|60|10|tap:primary,tap:primary,tap:primary|count=3"
  "counter-solid|30|10|tap:primary|count=1"
  "counter-preact|30|10|tap:primary|count=1"
  "hud|40|10|tap:primary|toast=Rested, HP 120"
  "inventory|60|10|tap:item,tap:primary|message=Used Small potion (+0)"
  "inventory-vue|60|10|tap:item,tap:primary|message=Used Small potion (+0)"
  "settings|60|10|tap:primary,tap:primary,tap:primary|volume=100"
  "menu|40|10|tap:language,tap:language|title=Main menu"
  "list|200|90|drag:rows:-300,tap:row|status=Selected: Oak bow #79"
  "settings|60|10|tap:field,key:End,key:Backspace,type:yn|hello=Playing as Averyn"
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
  header              regenerate the C header (packages/orion-capi/include/orion.h)
  demo [example] [args]  run an example (or a build folder) natively in orion-demo
  preview [example]   live preview of an example (default $default_example)
  hosts               build the C++ and Rust example hosts and run their shop scenario
  smoke               headless demos: text expectations and golden images
  scripts             headless demos driven only by gamepad actions or only by touch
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

wasm_bindings() {
  [[ -f packages/orion-preview/wasm/orion_wasm.js ]] || pnpm run build:wasm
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
  wasm_bindings
  pnpm run typecheck
  python3 "$limits"
}

test_all() {
  cargo test --workspace
  pnpm run test
}

header() {
  ORION_UPDATE_HEADER=1 cargo test -q -p orion-capi --test header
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

scripts() {
  local run example frames every script expect
  for run in "${script_runs[@]}"; do
    IFS="|" read -r example frames every script expect <<<"$run"
    demo "$example" --headless --frames "$frames" --step-every "$every" --script "$script" \
      --expect "$expect"
  done
}

hosts() {
  cargo build -q -p orion-capi -p orion-host-rust
  mkdir -p "$host_cpp_dir"
  g++ "${host_cpp_flags[@]}" apps/host-cpp/src/*.cpp "${host_cpp_libs[@]}" -o "$host_cpp_dir/orion-host-cpp"
  "$host_cpp_dir/orion-host-cpp" "$shop_dist" "$shop_schema" --out "$host_cpp_dir"
  target/debug/orion-host-rust "$shop_dist" "$shop_schema"
}

check() {
  build
  lint
  check_host_types
  test_all
  smoke
  scripts
  hosts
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
    header) header ;;
    demo) demo "$@" ;;
    preview) preview "$@" ;;
    smoke) smoke ;;
    scripts) scripts ;;
    hosts) hosts ;;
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
