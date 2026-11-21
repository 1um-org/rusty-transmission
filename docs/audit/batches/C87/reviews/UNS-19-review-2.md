# UNS-19 rest (daemon.rs) + RS-15 daemon notes, review 2 (opus, independent)

Commits 91f5ba2b and 44b8e4aa on C87 (head 44b8e4aa), against UNS-19-review-1.md (REJECT, 3 changes; COORD chose the revert for change 1) and the two non-blocking notes of RS-15-daemon-review-1.md.

## Verdict: REJECT (2 required changes, records only; the code is accepted)

## What holds

- **Change 1 (revert), done.** `git diff faa8eb84 44b8e4aa -- crates/daemon/src/daemon.rs` shows no hunk at either `tr_sessionClose` site: `SessionGuard::drop` (daemon.rs:103-104, timeout 15) and the contended config dir in `start()` (daemon.rs:810-811, timeout 1) are byte-identical to faa8eb84, SAFETY comments included. No `SessionRef::close` is left. The only daemon.rs changes against the base are RS-15's: the `OPT_*` constants (daemon.rs:221-244) and their uses, `wait_for_config_lock` (daemon.rs:757-772), `main() -> ExitCode` (daemon.rs:978-986).
- **Count.** `scripts/count-unsafe.sh .` gives `21 unsafe 21 SAFETY crates/daemon/src/daemon.rs` (base 21). By grep of `unsafe` outside comments: production lines 59, 66, 70, 74, 78, 86, 90, 104, 118, 126, 133, 143, 448, 632, 639, 811, 885, 894 = 18; tests (`rw31e_tests`, from daemon.rs:1025) 1037, 1039, 1061 = 3. Matches PLAN-units-unsafe.md:169 ("18 -> 18 ... 21 -> 21") and the fixer note table.
- **Change 2, done.** PLAN-units-unsafe.md:169 and UNS-19-fixer-note.md claim no removal and say nothing is left that UNS-19 alone can remove.
- **Change 3, homes, done** in PLAN-units-unsafe.md:169 and the fixer note: `on_rpc_callback` deref -> RW-17 (not RW-31d); libevent -> RW-31f; `tr_session*`, `as_ref`, `tr_sessionClose`, `run_in_session_thread` -> RW-17.
- **DEVIATIONS.** The 51 `[deviation: daemon.*]` anchors in daemon.rs are the same set as at faa8eb84 (sorted lists identical); DEVIATIONS.md has no `daemon.rs:<line>` references.
- **RS-15 note 1 (`compile_error!` wording).** lib.rs:33 comment and lib.rs:36 message now name fork/setsid and signal-mask semantics, no epoll. Fine.
- **RS-15 note 2 (double shim import, daemon_posix.rs:11-12).** The stated reason is true. `use libtransmission::shim::*` imports the items of `shim` (its `pub mod sys`, `pub use errno`, `B` ...), not the name `shim`. The file uses the path form `shim::B`, `shim::errno`, `shim::sys::evutil_socket_t` (daemon_posix.rs:23, 92, 186, 190, 210, ...). The other place `shim` could come from is `use crate::daemon::*` (daemon_posix.rs:9), but daemon.rs:18 `use libtransmission::shim;` is a private import, so a sibling module cannot glob it. Removing line 11 therefore gives E0433. I reasoned this from the source and did not compile it. (Removing the glob on line 12 instead would be a different change; that is utils-cell scope, not required here.)

## Required changes

1. **The RW-31f status line was not updated after the revert.** PLAN-units-rewrites.md:279 still gives the 91f5ba2b line numbers: "daemon.rs ... (122, 130, 137), event_del/free (148-149), `periodic_update_cb` deref (636), event_new/add (888, 897)". The current lines are: event_base_new 118, event_base_dispatch 126, event_base_free 133, event_del/free 144-145 (the `unsafe` block is at 143), `periodic_update_cb` 632-633 (deref at 633), event_new 885, event_add 894. Also, the daemon_posix.rs list leaves out two libevent sites that review 1 cited (daemon_posix.rs:118-119): the `poll_fd_cb` libevent callback (daemon_posix.rs:92, with its derefs at 94 and 96) and `event_base_loopexit` (daemon_posix.rs:119). Add them so the rest is not lost. Also make the same small fix in PLAN-units-unsafe.md:169 and the fixer note ("What the unit named", libevent bullet): "143-144" should be "143-145" (or 144-145 for the call lines, as written for daemon_posix 135-136).
2. **The RW-17 "Adds" line is stale.** PLAN-units-rewrites.md:163 still says "`SessionRef::close` (`unsafe fn`, daemon.rs:89) goes away once `tr_sessionClose` consumes an owning handle". That code was reverted (44b8e4aa). It also cites the deref as "daemon.rs:640-643"; it is now daemon.rs:636-639 (deref at 639). Reword it to name the two `tr_sessionClose` sites (daemon.rs:104, 811), which go away with the owning handle, and correct the line numbers.

## Not re-run

No cargo run. 44b8e4aa returns both call sites to the base text, and 91f5ba2b touched only those sites plus lib.rs strings and docs. The fixer reports 23 passed.
