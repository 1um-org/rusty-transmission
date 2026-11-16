# scripts/rpc-diff.sh
lines: 174 | unsafe: 0

## BUG?
- scripts/rpc-diff.sh:171,174 — a harness failure for a group only prints a line, and the script always ends with `exit 0`, so the caller cannot see a failed run.

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- scripts/rpc-diff.sh:136-144 — three near-identical `docker create` invocations (ref, SELF ref, Rust) could be one function taking the image and env.
- scripts/rpc-diff.sh:72-74,83-84,103-106,152-154 — the `docker run ... -v "$T":/t:ro ...` pattern is repeated four times.

## COMPLEXITY
- scripts/rpc-diff.sh:115-172 — per-group loop, about 10 branch points, nesting depth 3.

## REWRITE?
no — Shell harness; the exit status and the duplicated container setup are the items to fix.
