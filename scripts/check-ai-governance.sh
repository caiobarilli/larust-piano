#!/usr/bin/env bash
set -euo pipefail

STAGED=false
if [ "${1:-}" = "--staged" ]; then
  STAGED=true
fi

for f in .ai/*.md; do
  if $STAGED && git diff --cached --name-only -- "$f" | grep -q .; then
    content=$(git show ":$f")
  else
    content=$(cat "$f")
  fi

  cap=$(printf '%s\n' "$content" | sed -n 's/^Teto: \([0-9]\+\) linhas$/\1/p')
  lines=$(printf '%s\n' "$content" | wc -l)
  echo "$f: $lines / ${cap:-none} lines"
  if [ -n "$cap" ] && [ "$lines" -gt "$cap" ]; then
    echo "ERROR: $f line count ($lines) exceeds declared cap ($cap)" >&2
    exit 1
  fi
done

for link in .agents/skills/*; do
  test -L "$link" || { echo "ERROR: $link must be a symlink to .ai/skills/" >&2; exit 1; }
  test -f "$link/SKILL.md" || { echo "ERROR: $link/SKILL.md is broken or missing" >&2; exit 1; }
done
