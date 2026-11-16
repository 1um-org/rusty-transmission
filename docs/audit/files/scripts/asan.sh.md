# scripts/asan.sh
lines: 105 | unsafe: 0

## BUG?
- scripts/asan.sh:102-103 — `run_group` (L75-83) always returns the status of printf|tee, so xargs exits 0 even when a group reports ASAN-ERROR, LEAK or timeout; `test` mode never fails the caller.
- scripts/asan.sh:41-42 — build() pipes cargo through tail/tee and its status is never checked; a failed build is ignored at L57 (smoke) and L73 (test), so stale binaries may run.
- scripts/asan.sh:77 — `--target aarch64-unknown-linux-gnu` is hard-coded while every other call uses `$tgt` (L21).

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- scripts/asan.sh:21,77 — the target triple is written twice; use `$tgt` in both places.
- scripts/asan.sh:86-100 — group enumeration in a brace block with inline python and sed pipelines; could be one helper function.

## COMPLEXITY
- scripts/asan.sh:86-100 — group builder block, about 6 branch points, nesting depth 3 (brace block, while, if, for).

## REWRITE?
no — Shell driver; the exit-status and unchecked-build issues are the fixes needed.
