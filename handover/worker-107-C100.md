# worker-107-C100 handover (opus fixer, COORD 107, cell A106): BUG-100 per-field drop

State: **UNBUILT**. Code, tests and records are committed; nothing was compiled or run in the container
(heavyA3.lock and heavyA2.lock were both taken when tried; no slot was held, so none to release). Host-only checks done:
devcheck rc 0, count-unsafe rc 0. Worktree target/wt/A106-C100 has no target/ dir; it has an untracked upstream/ copy
(rsync, no .git) and scratch/ (both untracked; delete with the worktree).

## Commits on A106-C100 (from d55e5221)
- picks of d0e7acab..ee15cb2e (A106-C102): 75d3acd4 .. f8796892. Order differs from the source in one place: 2babbb65
  (C102c records) was skipped by the sequencer after a stop and re-picked after ffd2557f, as 92a75bab. Conflicts
  (DEVIATIONS.md, UPSTREAM_BUGS.md, PLAN-units-bugs.md) resolved keep-both; the pre-amendment session.619/621 rows were
  replaced by C102c's amended rows (no duplicate ids).
- 0fe29f28 S4 contract comment: names closeImplPart2's web_ drop (session.621) as the close path (RC45 S3).
- 09d7bdd3 tests (unbuilt): src/tests/bug100_regress.rs (T0, T1, T2, T3), src/tests/bug100_miri_model.rs, 2 lines in
  src/tests/mod.rs.
- 6c350fc5 fix (unbuilt): session.rs macros 3425-3461, tr_sessionClose 6687-6707, struct comment 3361, # Safety.
- 0531b45a records (unbuilt): DEV session.618 (new, appended), session.357 amended, PLAN BUG-100 entry, BUG-100-note.md.
- last: C100-devcheck.log, C100-count-unsafe.log (host), C100-M1.patch (mutation), c100-repeat.sh, this file.

## Run plan (a builder with a heavy slot; PROJ=swa; everything in the dev container via scripts/dev.sh)
Before every build: `git apply docs/audit/batches/A106/BUG-95-locked-lines.patch docs/audit/batches/A106/S4-locked-lines.patch`;
before every commit: `git apply -R` of both. Logs to docs/audit/batches/A106/C100-*.log.
1. Build: `scripts/dev.sh cargo test -p libtransmission --lib --no-run`. Fix compile errors in my files only (likely
   spots: the macro expansion inside the unsafe block of tr_sessionClose; `thread_local!` + `create__2` in
   bug100_regress.rs; inner attribute placement in bug100_miri_model.rs).
2. fmt (container only): `scripts/dev.sh rustfmt --edition 2021 crates/libtransmission/src/tests/bug100_regress.rs
   crates/libtransmission/src/tests/bug100_miri_model.rs crates/libtransmission/src/session.rs`, then the same with
   `--check` -> C100-fmt.log (rc). If rustfmt changes session.rs outside my lines, keep only my hunks. Commit
   "rustfmt only".
3. Base (code = 0fe29f28 + the test commit): `git checkout 0fe29f28 -- crates/libtransmission/src/session.rs`, then
   `cargo test -p libtransmission --lib tests::bug100_regress -- --skip bug100_second` -> C100-base.log (T0 fails, T1
   and T2 pass), and `cargo test ... --exact tests::bug100_regress::SessionTest_bug100_second_panicking_field_is_caught_not_aborted`
   (TEST_F names the function `<fixture>_<name>`, shim/gtest.rs:785-795; the first draft of this line omitted the fixture
   prefix, matched no test and would have printed `running 0 tests`: RC100 M1. Re-run with the full name: one test, aborted,
   docs/audit/batches/A106/C100e-base-T3.log line 433. The test is renamed in C100b to ...SessionTest_bug100_second_panicking_field_aborts)
   -> C100-base-T3.log (abort expected: "panic in a destructor during cleanup" / SIGABRT; container only). Then
   `git checkout HEAD -- crates/libtransmission/src/session.rs`.
4. Mutation: `git apply docs/audit/batches/A106/C100-M1.patch`, run tests::bug100_regress -> C100-M1.log (T2 fails on
   the lock assertion), `git apply -R` it.
5. Head: tests::bug100_regress -> C100-head.log (4 pass). Modules: session_test, web_test, rpc_test, ip_cache_test,
   torrent_test (and torrents_test) -> C100-mod-<m>.log; tests::bug99_regress, bug99_web_fetch_regress,
   bug102_regress (bug101 test is in it), bug102b_regress -> C100-mod-bug99-102.log.
6. Repeat: `scripts/dev.sh bash docs/audit/batches/A106/c100-repeat.sh 20` -> C100-repeat.log.
7. line-check (tools/line-check, as in C102e-line-check.log) -> C100-line-check.log; devcheck and count-unsafe again
   after fmt -> C100-devcheck.log, C100-count-unsafe.log (production delta 0: session.rs 287/287).
8. ASan: `scripts/asan.sh test tests::bug100_regress` -> C100-asan.log (rc 0; LeakSanitizer must show no
   rust-project leak: that is the "memory freed" evidence for T2/T3). asan.sh appends to ci-logs/asan-p4.log:
   `git checkout -- ci-logs/asan-p4.log` before committing.
9. Miri: `MIRI_ONLY=bug100_miri_model scripts/miri.sh tests::bug100_miri_model` -> C100-miri-sb.log, then with
   `MIRI_TREE=1` -> C100-miri-tb.log (copy the console output and the rows of target/linux-nightly/miri-results*.tsv for
   these tests; restore ci-logs/miri-p4.log with `git checkout --`). Expected (model header): SB close_old UB,
   ctor_roundtrip UB, fa_transmute UB, late_old UB (data race), close_new toolchain-dependent, the rest clean; TB the
   same except close_old and fa_transmute clean. miri.sh exits non-zero on the expected UB rows: record that, it is the
   expected FAIL. A case not run stays "written, not run" in BUG-100-note.md.
10. Replace "Pending"/"unbuilt"/"written, not run" in BUG-100-note.md and the PLAN BUG-100 entry with the results;
   commit logs; release the slot (`rmdir`), delete target/wt/A106-C100/target.

## Gotchas
- T2/T3 bound: 60 s per close; expected ~6 s (session_thread_'s Deadline 5 s wait on the panicked loop).
- T3 on the base aborts the whole test process: run it alone (`--exact`).
- The fixture's config dir is `this.base.sandboxDir()`; the lock check is `tr_configDirIsContended` (flock: in-process
  contention is seen, config_dir_lock_test.rs:41-46).
- Decisions for COORD (DECISIONS.md lines not written by me; COORD's D- range): T2 redesigned per the addendum
  review sec. 7 (test timer, not a requeuing post); T0 (order check from source text) and T3 (second panic) added beyond
  the ruled T1/T2 because T1/T2 pass on the base by design and the brief asks for a base-fail.
- Finding (rule 12, not fixed): timer_ev.rs:360-373 handleTimer: if a timer callback panics without dropping its own
  timer, `running_alive_` keeps pointing at the unwound `alive` local; a later drop of that timer
  (EvTimer::drop, timer_ev.rs:415-426) writes through it (stack use after return). T2/T3 avoid it by dropping the timer
  inside the callback first.
- Slip: one host `for` loop (listing conflict markers; no waiting, no process control) against worker rule 6.
