# C77-1a review: `sigfd_is_closed_once`, old vs new (D-697, D-698)

Reviewer: opus REVIEWER for COORD 77. Read-only (git show / grep / sed only; no cargo, no edits outside this file).

## Sources read
- Old test: `git show 7ef247e7:crates/daemon/src/daemon.rs`, lines 2296-2316 (`#[cfg(test)] mod sigfd_tests`).
- Old production: `tr_daemon` Drop (daemon.rs:63-74, empty body; `sigfd_: Option<OwnedFd>` closes by its own drop), `tr_daemon::cleanup_signals` (7ef247e7 daemon_posix.rs:211-237: event_del/free if non-null, then `drop((*this).sigfd_.take())`), callers start() daemon.rs:2072 and `release_early_exit` daemon.rs:2264.
- New test: C61 worktree `target/wt/C61/crates/daemon/src/daemon_posix.rs` lines 189-206 (`#[cfg(test)] mod sigfd_tests`), written in 245e86d5; ad18778d did not touch the test.
- New production: `SigGuard` + `impl Drop for SigGuard` (daemon_posix.rs:46-62; Drop frees the event if non-null, the `OwnedFd` field then closes the fd), `setup_signals` (88-104), owner `Live.sig: Option<SigGuard>` (daemon.rs:168), cleanup `live.sig = None` in start() (daemon.rs:803), early-return path drops `live` (daemon.rs:738-743).
- Record: docs/audit/batches/P02/c61-test-changes.md, Part 1 §1 table row and §2 item #7 (main checkout).

## What the old test proved
Order: (1) daemon owns fd A; (2) **first close path** `cleanup_signals` closes A; (3) a later pipe is opened and (normally) reuses number A; (4) **second close path** `drop(daemon)` runs; (5) the later pipe is still usable. Step 5 can only fail if step 4 closes A again, and only because step 3 happens *between* the two close paths. That is the whole point of the BUG-52 (A14-B13) regression test: "cleanup_signals and Drop both close sigfd_; the second close hits a reused fd".

## What the new test proves
Order: (1) `SigGuard` owns fd A; (2) `drop(guard)` (the only close path executed); (3) later pipe opened; (4) write/read on later pipe. No code that could close anything runs between (3) and (4). Any double close inside `SigGuard::drop` (e.g. someone adds `libc::close(self.fd.as_raw_fd())` before the field drop) happens *before* the later pipe exists, returns EBADF silently and the test still passes. **The check cannot fail; the test is vacuous as a double-close detector.**

The production code is in fact safe today: the fd has a single owner (`OwnedFd` in `SigGuard`), `DaemonRt` holds no fd, and `live.sig = None` followed by the drop of `live`/`DaemonRt` cannot close it twice. But the test no longer demonstrates that; it only demonstrates that dropping a guard does not panic. The new production code still has two steps on the normal path (cleanup `live.sig = None`, daemon.rs:803, then the drop of `Live` at the end of start() and of the boxed `DaemonRt` later), so the old two-step shape maps directly onto it and should be kept.

## Assertion / check table

| # | Old check (explicit or implicit) | Status | Where in new | Reason given | Reason holds? |
|---|---|---|---|---|---|
| A1 | `std::io::pipe()` succeeds (`expect("pipe")`) for the signal fd stand-in | KEPT | daemon_posix.rs:197 | - | - |
| A2 | Implicit: the fd is owned by the daemon object (`daemon.sigfd_ = Some(sig_r.into())`) | CHANGED | :198, owned by `SigGuard { ev: null, fd }` | #7: `tr_daemon`/`sigfd_` no longer exist | Yes: `SigGuard` is the production owner (Live.sig, daemon.rs:168) |
| A3 | Implicit: the cleanup path runs and closes the fd (`cleanup_signals(&mut daemon, null)`, null-event branch skipped) | CHANGED | :199 `drop(guard)` (null-ev branch of `SigGuard::drop` skipped, as before) | #7: call form, `cleanup_signals` gone | Yes for the call form: production cleanup is `live.sig = None` = drop of the guard |
| A4 | Implicit: a later pipe is opened **between** the cleanup path and the Drop path, so it reuses the closed number while a second close is still to come | CHANGED (order) | :201, now opened **after** the only close | #7 mentions "(the later pipe is opened after the drop of the guard)" but gives no reason and calls the expectation "the same" | **No.** This reordering removes the window the test exists to probe |
| A5 | Implicit: the owner's Drop path runs after cleanup (`drop(daemon)`), i.e. both close paths execute | DROPPED | none; no second path runs (no owner `Option`/`Live`/`DaemonRt` drop) | none in #7 | **No.** Production still has cleanup-then-owner-drop (daemon.rs:803 then end of start()); "SigGuard cannot be dropped twice" is a type argument, not what the test checked |
| A6 | `later_w.write_all(b"x")` succeeds | KEPT | :202 | - | - (but now runs with no preceding second close, so it can no longer fail for the BUG-52 reason) |
| A7 | `later_r.read_exact(..)` succeeds, i.e. the later fd was **not** closed by the second close path; msg "fd of a later pipe was closed by Drop" | CHANGED (effect) | :204, msg "closed by a second close" | #7: only the message changed | **No.** Text kept, but with A4/A5 changed it is vacuous: it cannot fail |
| A8 | `drop(sig_w)`: write end kept alive until the end (so `sig_r` is a real pipe end, not reclaimed early) | KEPT | :205 | - | - |
| A9 | Test compiled/run under `#[cfg(test)]` on every target (not Linux-only) | KEPT | :189 | - | - |

Counts: KEPT 4 (A1, A6, A8, A9), CHANGED 4 (A2, A3, A4, A7; A2/A3 with a valid reason, A4/A7 without), DROPPED 1 (A5).

Neither version asserts that the later pipe actually got the same number (A4 relies on lowest-free-fd reuse; parallel test threads can race it). Not required for restore; optional strengthening below.

## c61-test-changes.md item #7 check
- Lists the construction change (A2, A3) with an implicit valid reason (old API gone): OK.
- Mentions the reorder (A4) but as "call form" with no reason, and states "The expectation ... is the same": **incorrect**; the reorder plus the missing owner drop (A5) make the expectation unfalsifiable. A5 (dropped second close path) is not listed at all.
- Classifies #7 as "call form"; under D-697 it is an assertion/expectation change (the effective check was lost).
- Line ranges wrong: new test is daemon_posix.rs:189-206 (fn 195-206), not 196-210; old is daemon.rs:2296-2316 (fn 2302-2316), not 2303-2320.
- Part 1 §1 row says "same purpose": true of intent, not of effect. Verdict line "no assert ... changed in content" is wrong for #7.

## Verdict: RESTORE

### Fix 1: daemon_posix.rs (C61 worktree), replace the body of the existing test in place (same name, keeps the move traceable)

Replace lines 194-206 (the comment, `#[test]` and `fn sigfd_is_closed_once` body) with:

```rust
    // BUG-52 (A14-B13): the cleanup path and the owner's Drop path both run; the descriptor must be closed exactly
    // once, so the Drop path must not close the number a later open has reused. Order as in the 1:1 test (D-697):
    // cleanup, later open, Drop, check. Production: start() runs `live.sig = None` (cleanup), then `Live` and the
    // `DaemonRt` are dropped.
    #[test]
    fn sigfd_is_closed_once() {
        let (sig_r, sig_w) = std::io::pipe().expect("pipe");
        let daemon = DaemonRt::default();
        let mut sig: Option<SigGuard> = Some(SigGuard { ev: std::ptr::null_mut(), fd: sig_r.into() });
        // The cleanup path (start(): `live.sig = None`); the null event is the test's no-event case.
        drop(sig.take());
        // A later open reuses the descriptor number that the cleanup closed.
        let (mut later_r, mut later_w) = std::io::pipe().expect("pipe");
        // The owner's Drop path, after the cleanup.
        drop(sig);
        drop(daemon);
        later_w.write_all(b"x").expect("write");
        let mut byte = [0u8; 1];
        later_r.read_exact(&mut byte).expect("fd of a later pipe was closed by Drop");
        drop(sig_w);
    }
```

Notes for the fixer:
- `DaemonRt` is `pub` in daemon.rs with `impl Default` (no Drop, no side effects) and is in scope via `use super::*` -> `use crate::daemon::*`. `SigGuard` fields are `pub(crate)`.
- `drop(sig.take())` (not `sig = None` after an initial `Some`) avoids an `unused_assignments` hit (crates/daemon/src/lib.rs:6 lists that lint).
- Failure message restored to the old text "closed by Drop" (the old line is the reference under D-697).
- Optional, not required: if the fixer wants the fd-reuse precondition visible, capture `let closed = sig.as_ref().unwrap().fd.as_raw_fd();` before the take and, after opening the later pipe, only log (not assert) `later_r.as_raw_fd() == closed`, because parallel test threads can take the number first. Do not turn it into an assert.
- Run only the daemon crate unit test for this module (worker rule); no crash signals involved (plain pipes, no signal sent).

### Fix 2: docs/audit/batches/P02/c61-test-changes.md

Replace the Part 1 §1 table row for `sigfd_is_closed_once` with:

```
| `sigfd_is_closed_once` | crates/daemon/src/daemon.rs:2302 (mod sigfd_tests, line 2297) | crates/daemon/src/daemon_posix.rs:195 (mod sigfd_tests, line 190) | 245e86d5 (RW-25); order restored by C77 (D-697 review c77-1a) | MOVED with the daemon rewrite (same name); body rewritten onto `SigGuard`. 245e86d5 dropped the second close path and opened the later pipe after the only close, which made the check unfalsifiable; C77 restored the old order (cleanup, later open, owner Drop, check). Not removed. daemon.rs gets a new test `stop_after_base_is_freed_is_a_noop` in its place (count 2 -> 2) |
```

Replace §2 item #7 with these rows (7a-7e):

```
| 7a | daemon_posix.rs:195-215 (was daemon.rs:2302-2316) | sigfd_is_closed_once (moved) | 245e86d5 | call form | owner: `let mut daemon = tr_daemon::default(); daemon.sigfd_ = Some(sig_r.into());` -> `let daemon = DaemonRt::default(); let mut sig: Option<SigGuard> = Some(SigGuard { ev: null_mut(), fd: sig_r.into() });`. Reason: `tr_daemon.sigfd_` no longer exists; production owner is `Live.sig: Option<SigGuard>` (daemon.rs:168) and the daemon object is `DaemonRt` |
| 7b | same | sigfd_is_closed_once | 245e86d5 | call form | cleanup path: `unsafe { tr_daemon::cleanup_signals(&mut daemon, null_mut()) }` -> `drop(sig.take())`. Reason: `cleanup_signals` no longer exists; production cleanup is `live.sig = None` (daemon.rs:803). Null event kept (no-event branch of `SigGuard::drop`) |
| 7c | same | sigfd_is_closed_once | 245e86d5, restored by C77 | assertion/expectation | 245e86d5 opened the later pipe after the only close and removed the second close path (`drop(daemon)`), so the `read_exact` check could not fail. C77 restored the 1:1 order: cleanup, later pipe, then the owner Drop path `drop(sig); drop(daemon);`, then the check. Net change vs base: none in order or expectation |
| 7d | same | sigfd_is_closed_once | 245e86d5, restored by C77 | assertion/expectation (message) | `read_exact` message "fd of a later pipe was closed by Drop" -> "closed by a second close" (245e86d5) -> restored to "fd of a later pipe was closed by Drop" (C77). Net change vs base: none |
| 7e | same | sigfd_is_closed_once | 245e86d5, C77 | comment | "cleanup_signals and Drop both close sigfd_; the second close hits a reused fd" -> comment naming the new cleanup (`live.sig = None`) and Drop paths (`Live`, `DaemonRt`). Reason: old names gone |
```

And in "Verdict (C61)": change "No test removed; no assert, expected value or timeout changed in content." to "No test removed. #7 (sigfd_is_closed_once) lost its effective check in 245e86d5 (second close path dropped, later pipe reordered); restored by C77, net change vs base is call form only (7a, 7b, 7e)."
Line numbers in 7a-7e assume Fix 1 replaces lines 194-206 as given; the fixer adjusts them to the landed file.
