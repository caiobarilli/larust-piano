#!/usr/bin/env bash
set -euo pipefail

mode="${1:?usage: check-staged-fmt.sh <rust|terraform> <files...>}"
shift

status=0
for f in "$@"; do
  # Skip deleted files in index
  git cat-file -e ":$f" 2>/dev/null || continue

  case "$mode" in
    rust)
      if ! cmp -s <(git show ":$f") <(git show ":$f" | rustfmt --edition 2024); then
        echo "ERROR: staged Rust file is not formatted (run cargo fmt): $f" >&2
        status=1
      fi
      ;;
    terraform)
      if ! git show ":$f" | terraform fmt -check - >/dev/null 2>&1; then
        echo "ERROR: staged Terraform file is not formatted (run terraform fmt): $f" >&2
        status=1
      fi
      ;;
    *)
      echo "ERROR: unsupported mode '$mode'" >&2
      exit 2
      ;;
  esac
done

exit "$status"
