#!/usr/bin/env bash
# Step [e] of scripts/ci-inner.sh, verbatim, run from the repo root on the host.
set -euo pipefail
cd "$(dirname "$0")/.."
target="${CARGO_TARGET_DIR:-$PWD/target/b111-lc}"
export CARGO_TARGET_DIR="$target"
line_check="$target/debug/line-check"
cargo build -p line-check

# bash 3.2 (macOS) has no mapfile; paths contain no spaces.
translated=($(
  find crates tools \( -path tools/line-check/samples -o -name target \) -prune -o -name '*.rs' -print \
    | sort \
    | while IFS= read -r f; do
        if grep -qE '^[[:space:]]*//@ upstream:' "$f"; then
          echo "$f"
        fi
      done
))

if [ "${#translated[@]}" -eq 0 ]; then
  echo "line-check: no translated files yet"
else
  echo "line-check: ${#translated[@]} translated file(s)"
  "$line_check" --upstream upstream "${translated[@]}"
fi

"$line_check" --upstream upstream tools/line-check/samples/good.rs
echo "line-check self-test: good.rs passes"

rc=0
"$line_check" --upstream upstream tools/line-check/samples/altered.rs || rc=$?
if [ "$rc" -ne 1 ]; then
  echo "line-check self-test: altered.rs expected exit 1, got $rc" >&2
  exit 1
fi
echo "line-check self-test: altered.rs fails with exit 1 (expected)"
