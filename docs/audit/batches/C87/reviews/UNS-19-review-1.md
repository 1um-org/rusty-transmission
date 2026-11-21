# UNS-19 rest (daemon.rs), review 1 (opus, independent)

Commit 03ef3145 on C87, base faa8eb84. Verdict: **REJECT** (3 required changes; all small).

## What was checked
- Behaviour: unchanged. Same `tr_sessionClose` call, same arguments (15 in `SessionGuard::drop`, daemon.rs:108; 1 on the contended config dir, daemon.rs:814), same order (save, close, `rt.session.set(None)` at daemon.rs:107-109; log, close, `Err(ConfigDirContended)` at daemon.rs:812-815). Error paths unchanged.
- Count: `scripts/count-unsafe.sh` gives daemon.rs 20 (base 21), so 18 -> 17 production is what the script sees. The question is whether it is a real removal (D-685); see change 1.
- Tests: no test line touched (the diff is daemon.rs:88-92, 108, 814 only). Not re-run by me (the code change is call-site only; the fixer reports 23 passed).
- DEVIATIONS: 51 `[deviation: daemon.*]` anchors before and after; none moved or edited; DEVIATIONS.md has no daemon.rs line references.
- Earlier UNS-19 daemon items: raw `tr_daemon` receivers, FILE* (daemon.rs:32, `LogSink`), `CtorGuard`, frame-local state, `unsafe { tr_getopt }`, getpid are gone, as the note says.

## Required changes

1. **`SessionRef::close` hides the unsafe obligation in a safe fn; do not count it as removed (D-685).** `SessionRef` is `Copy` (daemon.rs:51-54) and copies stay alive after the close: `rt.session` (daemon.rs:203) still holds one until daemon.rs:109, and the watch-dir handler and speed probe capture copies (daemon.rs:313, 448). `close(self, ..)` (daemon.rs:89-92) takes the value by copy, so taking `self` enforces nothing. After it runs, the safe methods `as_ref`, `set`, `config_dir`, ... on any other copy use freed memory. The fn's own doc comment states the precondition ("the caller must not use the session afterwards", daemon.rs:88). A precondition on a safe fn is an `unsafe fn` contract. Both call sites still carry that obligation; only the keyword moved into the helper. That is the D-685 case ("moved into a helper ... counted removed"). Fix: either revert the daemon.rs hunk, or make it `unsafe fn close` with a `# Safety` section ("live session, no copy used afterwards"), keeping an `unsafe` block and a SAFETY comment at each of the two call sites. Either way production stays 18 (total 21). The real fix is RW-17's owning handle that `tr_sessionClose` consumes (PLAN-units-rewrites.md:159).

2. **Correct the records to match change 1.** In docs/audit/PLAN-units-unsafe.md:169 and docs/audit/batches/C87/UNS-19-fixer-note.md ("Unsafe" table, "Only a real removal is counted"), change "18 -> 17" / "21 -> 20" to no change (18 -> 18, total 21). State that daemon.rs has nothing left that UNS-19 alone can remove.

3. **Fix the homes of the remaining items** (PLAN-units-unsafe.md:169, fixer note "What the unit named"):
   - `on_rpc_callback` StopHandle deref (daemon.rs:640-643) -> **RW-17, not RW-31d**. The deref exists because `tr_sessionSetRPCCallback` takes `tr_rpc_func` + `*mut c_void` user data (session.rs:7631), which is session C API. RW-31d is the evhttp responder in rpc_server.rs (PLAN-units-rewrites.md:263-265) and would not change that signature. Name it as part of RW-17 (callback as an owned closure), or open a named unit for it.
   - The libevent sites (daemon.rs:122, 130, 137, 147, 636/638, 888, 897) -> RW-31f is the right home. RW-31f's "Where" (PLAN-units-rewrites.md:276) does not list `crates/daemon/src/daemon.rs` or `daemon_posix.rs`, though the daemon base also runs the mio poll-fd event (daemon_posix.rs:118-119, 184). Add a status line to RW-31f naming these daemon sites so the rest is not lost.
   - `tr_session*` wrappers, the `SessionRef::as_ref` deref, `tr_sessionClose`, and `run_in_session_thread` (daemon.rs:452; `unsafe fn` at session.rs:1955) -> RW-17: right.

## Could more go now (without RW-31f, RW-17, RW-31d)?
No. Every one of the 17 or 18 production sites is one of these:
- an `unsafe fn` from libtransmission over a raw `*mut tr_session` (8 + 1; needs RW-17);
- a libevent FFI call or callback (7 keywords, 9 calls; needs RW-31f, and the base is shared with daemon_posix.rs, outside this unit);
- the RPC user-data deref (needs a session API change).

Replacing the 1-second timer with a std loop would also mean rewriting daemon_posix.rs's poll-fd event, which is a design change and not unsafe removal. The "done as far as possible" claim holds once changes 1-3 are made.
