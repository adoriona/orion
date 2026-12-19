# shellcheck shell=bash

policy_forbidden_paths=(
  '_work/*'
  '.claude/*'
  '*.log'
  'target/*'
  'node_modules/*'
  '*/node_modules/*'
)

policy_assistant_text='co-authored-by|^[^[:alpha:]]*generated with|(^|[^[:alnum:]_])'
policy_assistant_text+='(claude|anthropic|chatgpt|copilot|ai-generated)([^[:alnum:]_]|$)'

policy_commit_types='feat|fix|docs|refactor|test|chore|ci|build|perf|style|revert'
policy_subject="^(${policy_commit_types})(\\([a-z0-9._-]+\\))?!?: [a-z0-9].*[^.]$"
policy_subject_max=100

policy_forbidden_paths_in() {
  local path pattern
  while IFS= read -r -d '' path; do
    for pattern in "${policy_forbidden_paths[@]}"; do
      # shellcheck disable=SC2053
      [[ "$path" == $pattern ]] && printf '%s\n' "$path"
    done
  done
}

policy_forbidden_staged() {
  git diff --cached --name-only -z --diff-filter=ACMRT | policy_forbidden_paths_in
}
