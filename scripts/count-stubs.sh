#!/usr/bin/env bash
# Usage: scripts/count-stubs.sh [repo-root]
# D-022: lists files whose first line contains FORWARD-STUB, and counts `forward stub:`
# occurrences (items). Always exits 0; Phase 3 requires both counts to be zero.
root="${1:-$(cd "$(dirname "$0")/.." && pwd)}"
nf=0; ni=0
while IFS= read -r f; do
  if head -n1 "$f" | grep -q 'FORWARD-STUB'; then
    c=$(grep -o 'forward stub:' "$f" | wc -l | tr -d ' ')
    echo "$c items  ${f#$root/}"; nf=$((nf+1)); ni=$((ni+c))
  fi
done < <(find "$root/crates" -name '*.rs' -not -path '*/target/*' 2>/dev/null | sort)
echo "TOTAL stub files=$nf forward-stub items=$ni"
exit 0
