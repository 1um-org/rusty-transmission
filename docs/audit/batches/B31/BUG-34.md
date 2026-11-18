# BUG-34 (B31-V): quark table

Fix and tests are in commits 804fb883 and 5ba21c6d (fixer note: docs/audit/batches/B31/BUG-34-fixer-note.md).

## What changed
- quark.rs: one lock for search, id and push; static strings are c"" literals; runtime strings are leaked with a trailing NUL and keep embedded NULs; unsafe 3 to 0.
- Parsed unknown dict keys (benc, JSON) are interned up to 4096 parser-minted quarks; past the cap the parse succeeds and the value is dropped.
- interned_string.rs: empty view is a valid NUL-terminated string.

## Records
- DECISIONS.md: D-3730.
- DEVIATIONS.md: quark.002, quark.003, variant_benc.010, variant_json.016 (all deliberate deviations from upstream).
- UPSTREAM_BUGS.md: yes (QUARK-RACE, QUARK-GROWTH, INTERNED-B11, A14-B2 NUL part).
- LEDGER.csv: no note required.
- DEFERRED: show.rs:752 (track other unit); `c_str()` still returns `*const c_char`.

## Tests
- Six bug34 tests in tests/quark_test.rs. Before FAIL / after PASS: ci-logs/gr-B31-BUG-34-before.log, ci-logs/gr-B31-BUG-34-after.log.

## Unsafe
- quark.rs 3 to 0; interned_string.rs 4 to 4; variant_benc.rs 1 to 1; variant_json.rs 3 to 3.
