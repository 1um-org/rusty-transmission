# tools/rpcdiff/selftest.py
lines: 87 | unsafe: 0

## BUG?
- none

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- tools/rpcdiff/selftest.py:61-75 — `test_status_and_header`, `test_text_session_id` and `test_transport` each rebuild `rpcdiff.Differ(LEG)` and call `compare` by hand, duplicating the `diff()` helper at line 18 without its return value.

## COMPLEXITY
- none

## REWRITE?
no — a small stdlib unittest file that checks the differ directly; keep as is.
