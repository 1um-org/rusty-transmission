# R13: review of P6 U19 (tr_verify_worker use-after-free), branch p6-u19 (f17e8c3)

## Verdict
ACCEPT. 0 HIGH, 0 MEDIUM, 3 LOW. Root cause and fix are right; mapping kept; no deadlock found.

## Checked
- Root cause: C++ session.cc:1434 `verifier_.reset()` runs ~tr_verify_worker (verify.cc:202: stop_current_, clear todo_, wait for verify_thread_id_ to clear). Port: session.rs:6450 `verifier_ = None` dropped the Box with no Drop, destructor() was never called. Complete: verifier_ is the only owner; the only other drop path is session teardown, which goes through the same field. Verdict "C++ has no such defect" is correct (C++ waits; port-introduced).
- Torrent removal/stop/re-verify (session.cc:2156 / session.rs:7783): C++ `remove()` sets stop_current_ and waits on stop_current_cv_ for the current node; the port's remove() (verify.rs ~L640) does the same, queued nodes are erased with on_verify_done(true). Same behaviour, so not affected, as the doc says.
- Deadlock: Drop runs destructor(), which takes verify_mutex_ briefly (released before the wait loop; the loop re-locks per 20 ms poll), so no lock is held across the wait. Verify thread exits holding the lock only to clear verify_thread_id_ and return. Mediator on_verify_done(aborted=true) (torrent.rs:6058) posts nothing to the session thread (the run_in_session_thread call is only on !aborted), so closeImplPart1 on the session thread waiting in Drop cannot be blocked by the verify thread needing the session lock. Drop on the verify thread itself: nothing there owns the worker, not reachable. Idempotent after explicit destructor(): yes.
- UB-verify-001: the u19 doc's proposed status text is right (race closed by verify.007; UAF closed by U19). In the repo UPSTREAM_BUGS.md still says `status: open` (UPSTREAM_BUGS.md:635): integrator must apply it (LOW-1).
- Mapping (G5): `//@ upstream: libtransmission/verify.cc` kept; Drop has a [p6-fix: U19] note and the DEV verify.101 row is proposed. The Drop block sits between the destructor mapping and the next `//|` block with no upstream line of its own; fine, ledger note given.
- Regression test verify.rs dropping_the_worker_waits_for_the_running_verify: gate keeps the thread inside on_verify_started; drop must block until on_verify_done(true). Without the Drop it fails by assertion (ci-logs/u19-regress-before.log, assert at verify.rs:883, left [] right ["done:true"]); not crash dependent. Deterministic in outcome: the 100 ms releaser only bounds the wait; with Drop the assert always holds (no timing race that can pass without Drop, since the thread cannot report done before the gate opens). Passes after (u19-regress-after.log). Magnet 30x runs: before 5/30 crash, after 0/30.
- Daemon impact / soak section: accurate. Trigger is session close with a verify queued/running (shutdown), not removal. "Not determined whether the 72 h run hit it" is the honest statement; checking daemon exit codes at stop is the right follow-up (LOW-3).

## ASan (nightly-2026-11-10, -Zsanitizer=address, docker p6-r13-*, scratch checkout of merge-base, removed afterwards)
- Before (merge-base): torrent_magnet lib tests, 24 runs: all passed, no AddressSanitizer report (ci-logs/u19-asan-before.log).
- After (p6-u19): torrent_magnet + dropping_the_worker_waits_for_the_running_verify, 20 runs: all passed (40 ok results), no report (ci-logs/u19-asan-after.log).
- So ASan did NOT flag a heap-use-after-free on the before code: the window is a native-timing race (5/30 native crashes) and ASan's slower execution did not hit it. The "before" proof therefore remains the native 5/30 crash and the deterministic assertion test, not ASan. The regression test was not run under ASan on a Drop-disabled build.

## Findings
- LOW-1 UPSTREAM_BUGS.md:635 UB-verify-001 still `status: open`; apply the u19.md text on integration (and DEVIATIONS verify.101 row, DECISIONS entry).
- LOW-2 crates/libtransmission/src/verify.rs:883 test uses wall-clock sleeps (5/50/100 ms); sound but a loaded host only makes it slower, not flaky. No action.
- LOW-3 docs/phase6/u19.md "Daemon impact": consider recording, when the soak ends, the daemons' exit codes at stop to settle whether the bug was hit.
