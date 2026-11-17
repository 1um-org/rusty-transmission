# tools/difftest/run_driver.py
lines: 72 | unsafe: 0

## BUG?
- tools/difftest/run_driver.py:60-67 — a chunk is accepted when the number of complete records equals the chunk length, but record names are never matched to `chunk[k]`; if the driver skips or reorders one input, all later records are attributed to the wrong inputs with no warning.
- tools/difftest/run_driver.py:25 — `driver, mode, cdir, out = args[:4]` has no usage check, so missing arguments raise a bare ValueError.

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- none

## COMPLEXITY
- tools/difftest/run_driver.py:13-68 — `main`: a while loop with nested for loops and about 9 branches, nesting depth 4.

## REWRITE?
no — the batching and crash-recovery logic is sound; the record-to-input mapping needs a name check, not a rewrite.
