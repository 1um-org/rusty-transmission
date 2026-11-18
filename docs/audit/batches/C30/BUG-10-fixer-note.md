# BUG-10 rest fixer note (C30-TOR): verify_state_ written on the session thread

Base: BUG-12 commit on C30-TOR (same context). Open item from docs/audit/batches/TB17/BUG-10.md "Left open".

## Change
- torrent.rs `tr_torrent__VerifyMediator::post_verify_state` (anchor torrent.589, new DEV row): `on_verify_started` and `on_verify_done` no longer call `set_verify_state` on the verify worker thread. They post the write to the session thread through `run_for_torrent` (BUG-12), keyed by torrent id, skipped when the torrent is gone or deleting. `on_verify_queued` already runs on the session thread and is unchanged. verify.rs is untouched.
- Choice (as D-2301 did for on_piece_checked, torrent.580): post with the id, not the torrent pointer. Ordering: the session queue is FIFO and the worker posts in call order (started, pieces, done), so every piece is applied between Active and None; `set_verify_state(None)` resets verify_progress_, so a `done` applied before a piece would leave progress non-zero (the test checks it). Done's own post (recheck_completeness etc., `!aborted`) is queued after the state write, so it still sees None. Called on the session thread (a queued verify aborted by verify_remove) the closure runs inline, as before.
- Known residue: a verify that ends, then a new verify queued on the session thread before the earlier `None` post ran, can see the state go Queued -> None -> Active (the later `started` post restores it); same window as the old race, now on one thread. `time_started_` stays on the mediator (worker only).

## Test (tests/c30_tor_regress.rs)
SessionTest_c30Bug10VerifyStateIsWrittenOnSessionThread (GR): session thread gated; the worker calls `on_verify_started`, then `on_verify_started`, `on_piece_checked(0, true)`, `on_verify_done(true)`; while gated the torrent must still be None, then Active; after the gate it must be None with progress 0.
Before (ci-logs/gr-C30-BUG-10-before.log): 3 failures (state written early twice, progress 0.030303031). After (gr-C30-BUG-10-after.log): passes; c30 tests 9 pass; module filters torrent 55, completion 20, verify 4, tb17_regress 7, Rename 6, Move 6, bug15a 3 pass; fmt, clippy -D warnings, line-check, devcheck 0 findings; full lib in the log.
The stress test tb17 `tb17Bug10RecheckWhileStatIsPolled` still passes (no TSan; not evidence).

## Unsafe
torrent.rs 332 -> 332 (two `unsafe` calls replaced by the one helper's two; 334 on the port base), verify.rs 6 -> 6, torrent_ctor.rs 5, completion.rs 0. tests/c30_tor_regress.rs 14 -> 20 (the new test, SAFETY notes on all). TOTAL 3582 -> 3588 (all in the test file; production modules do not grow; base without the new test file was 3571).

## DEFERRED
none.
