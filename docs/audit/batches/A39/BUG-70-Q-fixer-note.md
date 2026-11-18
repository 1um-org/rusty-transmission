# BUG-70 Q fixer note (A39-Q)

Status: closed by BUG-34. B31 quark.rs `quark_new_locked` (quark.rs ~3053): static search (immutable table), then ONE `my_runtime` lock held over runtime search, `rt.len()` (id) and `rt.push`. Lookup+len+push are atomic; no race.

Changes:
- tests/quark_test.rs: new `bug70_concurrent_overlapping_interning_maps_back` (8 threads x 3 rounds, 200 shared + 200 own fresh strings each; cfg(miri): 3 threads, 6+4 strings, 1 round): every id maps back, equal strings equal ids, distinct strings distinct ids, lookup agrees. Added `bug70_table_lock()` held by it and by every bug34_* test of the file: those measure the process-wide table size (growth, nul) and were flaky next to a bulk interner (9/10 failures in the first loop run, before the lock).
- announce_list.rs: A38 leaf `intern_lock` removed (was only a mitigation for the old check-then-push; 3 sites). Proven unnecessary: bug69_concurrent_add_keeps_announce_urls + full announce_list_test (34), quark_test (10), variant_test (42) pass 12/12 loops without it.

Evidence: ci-logs/gr-A39-BUG-70-after.log (12 loops x quark_test/announce_list_test/variant_test, 36 "test result: ok", 0 FAILED). No failing "before" (race absent in base). Unsafe TOTAL 3365 before/after; announce_list 4/4, quark/tests 0 change.
Gates: fmt, clippy -D warnings, line-check (announce_list, quark, quark_test), devcheck 0 findings.
No DEV rows. DEFERRED: none. Unit text for plan: "### BUG-70 ... closed by BUG-34; test + lock removal only" (no new bug).
