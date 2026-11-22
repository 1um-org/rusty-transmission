# Handover: worker 99-7 (RW-01 part 2, implementer), COORD 99, 2026-11-21

Worktree `target/wt/B99-RW01`, branch `B99-RW01` (base d88ae31f). Build dir `target/` deleted at the end (nobody reuses it).

## Done (commits, after eb5c1d9e)
- C3 non-W3 call sites: 50 files, 299 lines (design §2 rows minus W3 and strbuf_test). Does not build alone.
- Records + docs: DEVIATIONS (DEV tr_strbuf.023 p6-fix, .024 compile; WITHDRAWN .011, .020, strbuf_test.003; CORRECTION .001-.010/.012-.015/.017, .016/.018/.019, .021/.022, strbuf_test.001/.002, torrent.352/.501, crypto_test.003), UPSTREAM_BUGS notes (UB-tr_strbuf-001/-002, section "RW-01 notes (B99)"), LEDGER `last-1to1:d88ae31f` (tr-strbuf.h, strbuf-test.cc rows), PLAN-units-rewrites RW-01 "Status (B99, D-10520): gated: pending (B99)" with N-9. Unit record `docs/audit/batches/B99/RW-01-test-changes.md` (187 part-2 test lines + strbuf_test part-1 hunks), rebase list `docs/audit/batches/B99/RW-01-rebase-list.md` (33 W3 lines, old/new text, all old lines unique at d88ae31f), logs `RW-01-part2-*.log`.
- C4 W3 call sites LAST: 7 files, 33 lines, one line each (torrent.rs 18, session.rs 5, move_test.rs 5, rpcimpl.rs 2, inout.rs 1, webseed.rs 1, resume.rs 1). First building head.

Totals: 57 call-site files (+ tr_strbuf.rs, strbuf_test.rs from part 1 = 59, as the design), 332 call-site lines (+ strbuf_test = the design's 411). No file outside the design list touched.

## Evidence (on the final tree)
- `cargo build --workspace --all-targets` rc 0, 0 warnings (RW-01-part2-build.log); `cargo fmt --all --check` rc 0; `cargo clippy --workspace --all-targets -- -D warnings` rc 0.
- Tests: strbuf + crypto_test + a44_ub_regress 43/0 (27 strbuf incl. 10 goldens, overwritten-terminator, phase6_moved_from_nul_slot_no_panic); touched modules 315 passed / 0 failed / 2 ignored (WatchDir DISABLED_retry_*, pre-existing); utils + daemon crates all pass.
- devcheck rc 0 (1898 DEV rows, findings 0). Unsafe (count-unsafe.sh): before prod 1150 / tests 761 (1911), after 1150 / 758 (1908); only strbuf_test.rs 3 -> 0.

## Notes for the COORD
- Argument fixes beyond the design's kinds: `&CStr` parts from `cs(..)` -> `cs(..).to_bytes()` (copy_test 50/63, test_fixtures 854, remove_test 354, move_test 141/146/297/399); `this.base.sandboxDir()` (Vec) -> `&...` (dht_test 1163/1342); `delimiter: u8` -> `&[delimiter]` (announcer_http 1070); `self.info_hash_string()` -> `&...` (magnet_metainfo 441); `&bformat!` kept as a part (open_files_test 340/364).
- torrent.rs 7695 `newpath.sv() == oldpath`, 7715 `newpath.sv() == &name[..]` (N-5).
- Rebase onto track A: use RW-01-rebase-list.md; the other W3 files have no strbuf line.
- Remaining per design §6: G0 on the rebased C4 head, GT/GL, full asan, opus unit review.
