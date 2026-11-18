# BUG-33: serializer Field typed by owner (SER-B8), part S

Fix and tests are in commit b9fe28a0 (fixer note: docs/audit/batches/B31/BUG-33-fixer-note.md).

## What changed
- serializer.rs: Field::load takes `&mut MemberPtr::Owner`, Field::save takes `&MemberPtr::Owner`; Field implements Field__Item<M::Owner>. The two unsafe pointer casts are removed. FieldsTuple impls unchanged; no caller edited.
- Run-time behaviour unchanged (compile-time typing only).

## Records
- DECISIONS.md: D-3740.
- DEVIATIONS.md: serializer.020 (new row, anchor at serializer.rs:550).
- UPSTREAM_BUGS.md: no. LEDGER.csv: no note required.

## Tests
- Type-level GR (compile_fail doctest on Field): before ci-logs/gr-B31-BUG-33-before.log (FAILED, compiled); after ci-logs/gr-B31-BUG-33-after.log (ok).
- lib serializer filter: 17 passed.

## Unsafe
- serializer.rs 2 to 0.
