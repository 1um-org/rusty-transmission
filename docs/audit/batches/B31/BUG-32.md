# BUG-32 (B31-V): benc and JSON

Fix and tests are in commit 6f26a440 (fixer note: docs/audit/batches/B31/BUG-32-fixer-note.md).

## What changed
- benc.rs: empty or truncated input sets the error (BENC-B5); a fresh Context gives an empty token span (BENC-B6, soundness part only).
- variant_json.rs: u64 above i64::MAX is a double; the empty-key assert is removed.
- variant.rs: Val for u64/usize saturates at i64::MAX.
- variant_benc.rs: write_real heap-formats the double (no 64-byte assert).

## Records
- DECISIONS.md: D-3731.
- DEVIATIONS.md: benc.003, variant.008, variant_benc.011, variant_json.017, variant_json.018 (plus variant_json.016 from BUG-34).
- UPSTREAM_BUGS.md: yes (BENC-B5, BENC-B6 partial, JSON-B7, UB-variant_benc-001, X-DEBUG-ASSERTS).
- LEDGER.csv: no note required.
- DEFERRED: BENC-B6 Context<'a> lifetime redesign (unless the follow-up commit lands it); key() still dereferences a stored raw view (benc.rs:265).

## Tests
- Five bug32 tests in tests/variant_test.rs. Before FAIL / after PASS: ci-logs/gr-B31-BUG-32-before.log, ci-logs/gr-B31-BUG-32-after.log.

## Unsafe
- benc.rs 6 to 6; variant.rs 10 to 10; variant_benc.rs 1 to 1; variant_json.rs 3 to 3.
