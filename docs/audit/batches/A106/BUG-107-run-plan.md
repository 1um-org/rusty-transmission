# BUG-107 run plan (worker 109-J2; written, not run)

Branch A106-J2. Files: `crates/daemon/src/daemon.rs`, new `crates/daemon/tests/bug107_session_thread.rs`. Linux container only (the daemon crate is Linux only). Commits: `f46aae12`-style test commit first (tests plus the test API surface with the OLD behaviour), then G1, G2, S1, G3.

## Base-fail / head-pass
Base = the tests commit (surface only, old behaviour); head = branch tip.

| test (filter `bug107`) | base | head | why |
|---|---|---|---|
| `bug107_g1_reload_waits_for_session_thread` | FAIL ("finished while the session thread was parked") | pass | reload ran on the caller's thread |
| `bug107_g2_save_waits_for_session_thread_and_saves` | FAIL (same) | pass | save ran on the caller's thread |
| `bug107_s1_contended_check_waits_for_session_thread` | FAIL (same) | pass | contention check ran on the caller's thread |
| `bug107_g3_watch_dir_add_runs_through_the_posted_closure` | FAIL (same) | pass | ctor, setters and add ran on the caller's thread |
| `bug107_refused_post_returns_the_error_at_once` | FAIL (reload/save return true, contended Ok, a bogus session pointer is dereferenced: crash or wrong result) | pass | refused post gives false / Err / logged Done |
| `bug107_g1_reload_stress_vs_reader` | not deterministic: ASan may report a use after free in the rule walk on the base | pass, no report | reload queued behind the session-thread reader |

The refused test on the base dereferences a bogus pointer (0x10): run it under the container only (SIGSEGV must not happen on the macOS host).

## Commands (container, project swa, heavy slot taken by the task; one build dir)
```
cargo test -p daemon --test bug107_session_thread            # all six
cargo test -p daemon --test bug107_session_thread bug107_g1  # one
```
Base: `git checkout <tests-commit>`, run the same in TWO invocations: five tests with `--skip bug107_refused`, then `bug107_refused_post_returns_the_error_at_once --exact` on its own (it dereferences 0x10 and SIGSEGVs the whole test binary; record it in the base log as "SIGSEGV (expected, deref of 0x10)", not a FAIL line; container only). Head: branch tip, all six. Record the 1-minute load (`uptime`) with each base log of the park tests: their base-fail needs the entry to finish inside the 700 ms park, so a base run that passes is rerun at a lower load before it counts as evidence. Repeat the park tests 20 times (committed in-container script, no host loops): they use only timeouts of 0.7 s (park) and 20 s (bounds).

ASan (the stress test; nightly, as scripts/asan.sh does): `scripts/asan.sh test -p daemon --test bug107_session_thread bug107_g1_reload_stress_vs_reader` (check the script's argument form). The park tests are the deterministic gate; the stress test only gives ASan something to find on the base (rule walk `tr_blocklistGetRuleCount` on the session thread against 100 reloads).

## Daemon filters
- `cargo test -p daemon --test rw31e_daemon` and `--test bug89_daemon`, `--test rw25_daemon`, `--test uns19_daemon`, `--test bug50b_writers`: unchanged files, must pass at head (SIGHUP, session-close, start-up paths go through the new entries).
- `cargo test -p daemon --lib` (the in-file tests of daemon.rs).
- Watch-dir end to end: `bug107_g3_...` above; a process-level check is any `rw31e_daemon`/`rw25_daemon` test that starts the daemon with `--watch-dir` (filter `watch`, `cargo test -p daemon watch`).
- The 390 daemon loop is gate-only (the COORD's cell gate), not run by the fixer.

## What the tests do not prove
- That no `&tr_session` is held on the daemon thread across the wait: shown by reading (`with_new_ctor` and `call_on_session_thread` hold a raw pointer and a channel; the only `&*p` borrows are inside the closures, on the session thread).
- A closure dropped unrun after it was queued (loop stopped with work queued): same drop path as the registry miss (the sender drops with the closure, `recv` returns Err); the miss is what the refused test drives.

## Unsafe in daemon.rs (scripts/count-unsafe.sh, daemon.rs is rustfmt-skipped): base 20, head 23 (+3).
