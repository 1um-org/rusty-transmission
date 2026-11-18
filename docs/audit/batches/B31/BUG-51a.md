# BUG-51a: transmission-edit, show, create (records)

Fix and tests are in commit ab0da09f (fixer note: docs/audit/batches/B31/BUG-51a-fixer-note.md).

## What changed
- edit.rs: an empty `-r` needle is rejected (edit.301).
- show.rs: scrape response over mpsc, let-else parse check, raw hash bytes, `<` in compareSecondField (show.252-.255).
- create.rs: `-s` scaling with checked_mul (create.251).

## Records
- DECISIONS.md: D-3741.
- DEVIATIONS.md: edit.301, show.252, show.253, show.254, show.255, create.251 (new rows).
- UPSTREAM_BUGS.md: "Fixed in audit (BUG-51a)" for A14-B1, A14-B2 (rest), A14-B11, UB-utils-003, UB-show-300.
- Anchors: the old `[upstream-bug: UB-utils-003]` and `[upstream-bug: UB-show-300]` anchors are already gone from crates/utils/src (show.rs carries show.252-.255); no anchor edit needed.

## Tests
- Before: ci-logs/gr-B31-BUG-51a-before.log (4 failed, 3 passed). After: ci-logs/gr-B31-BUG-51a-after.log (7 passed).

## Unsafe
- show.rs 14 to 12; create.rs 4 to 4; edit.rs 2 to 2.
