# tools/difftest/gen_lib_payload.py
lines: 28 | unsafe: 0

## BUG?
- tools/difftest/gen_lib_payload.py:7 — `root = sys.argv[1]` has no usage check, so running the script without DIR fails with a bare IndexError.

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- none

## COMPLEXITY
- none

## REWRITE?
no — a 28-line deterministic fixture writer; the only issue is the missing argument check.
