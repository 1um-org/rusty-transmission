# crates/utils/src/tests/p6_ud_edit.rs
lines: 59 | unsafe: 0

## BUG?
- crates/utils/src/tests/p6_ud_edit.rs:58 — the assertion `!contains("udp:B")` is weaker than the exact byte check used at line 48; a wrong `source` value or a wrong announce-list shape would still pass.

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- crates/utils/src/tests/p6_ud_edit.rs:5 — TEST-ONLY: `run_edit` is a copy of `run_edit` in crates/utils/src/tests/p6_u18_utils.rs:15 (differs only in how the temp path is built); share one helper.

## COMPLEXITY
- none

## REWRITE?
no — small regression tests tied to specific UB-edit fixes; keep as is and dedupe the helper only.
