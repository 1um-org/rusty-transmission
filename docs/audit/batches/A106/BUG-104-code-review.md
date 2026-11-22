# BUG-104 code review (worker 109-RC104, opus, read only; branch A106-RC104 at 40f32a7e)

Reviewed: `git log c637cc2f..40f32a7e` (b861a439 code + DEV row, 40f32a7e note/PLAN/devcheck). Unbuilt; checked by reading. Line numbers are at 40f32a7e unless marked.

## Verdict: FIX (3 MUST, all text/records; the code change itself is correct and should compile)

## Callers (whole workspace: crates/, tools/, daemon, utils, tests; `grep -rn` on the three names, target/ and upstream/ excluded)

| fn | callers | complete? |
|---|---|---|
| `bandwidthGroupWrite` | session.rs:4536 (`tr_sessionSaveSettings(session: &tr_session, ..)`, 4476) only | yes |
| `bandwidthGroupRead` | session.rs:4643 (`tr_sessionInitWithRPCCallback`) only | yes |
| `session_load_torrents` | session.rs:6929 (closure in `tr_sessionLoadTorrents`) only | yes |

No test, tool, daemon or utils caller; no function-pointer use. The note's caller table is right.

## Would it compile (by reading)

- Write: `session.bandwidthGroups()` is `&self -> &Vec<(tr_interned_string, Option<Box<tr_bandwidth>>)>` (session.rs:2812); the loop body is unchanged; the caller passes its own `&tr_session`. OK.
- Read: `unsafe { bandwidth_group_helpers::bandwidthGroupRead(session, config_dir) }` with `session: *mut tr_session` from `new_with_rpc_func` (8240) and `config_dir: &[u8]`. OK.
- load: `Box::new(move || unsafe { .. })` captures the same three `SessionPtr` copies as before and returns `()`; Send-ness is unchanged. OK.
- Inner `unsafe {}` blocks inside the two `unsafe fn` stay required (`#![warn(unsafe_op_in_unsafe_fn)]`, lib.rs:21), so no `unused_unsafe`. The `// SAFETY:` line between `/// # Safety` and `pub unsafe fn` (3603, 6845) follows the existing pattern (addIncoming 8403-8406, tr_sessionLoadTorrents 6912-6915).
- `scripts/count-unsafe.sh` on session.rs: rc 0 (no unsafe without SAFETY).

## Form (c) for bandwidthGroupWrite (BUG-106 class)

No new whole-session `&` is created. Before, `(*session).bandwidthGroups()` auto-ref'd a `&tr_session` inside the callee; now the callee receives the `&tr_session` that `tr_sessionSaveSettings` already holds (its parameter since RW-17, D-6930). The caller does **not** hold the session lock: the daemon builds that `&tr_session` with `SessionRef::as_ref` (daemon.rs:56-59) and calls it from the main thread at start (daemon.rs:859, after the RPC server is up) and at shutdown (daemon.rs:98 -> 80-82). That overlap was already there before BUG-104 and is not made wider (finding F-2 below). Form (c) is acceptable.

## `//|` lines

`git diff c637cc2f 40f32a7e -- crates/ | grep -E '^[-+]\s*//[|@]'` prints nothing: no upstream line changed, moved or dropped.

## MUST

**M1. DEV id clash: use `session.628`.** `session.627` is held by BUG-103 (branches A106-C103, A106-D103, A106-D106, A106-R05, A106-RC103). `session.628` is used on no branch (checked every A106-*, C100-* and port DEVIATIONS.md, and the `[deviation: ..]` tags in crates/). Rename in: session.rs:3708 and 4641 (tags), DEVIATIONS.md row, BUG-104-note.md (Unsafe booking), PLAN-units-bugs.md BUG-104 entry ("DEV session.627").

**M2. The SAFETY at the bandwidthGroupRead call states things that are false (session.rs:4642), and the `# Safety` text repeats them (3602).** "no thread or timer has run on it yet (the session thread starts below)": the session thread is spawned inside the constructor (session.rs:8246 `tr_session_thread::create()` -> session_thread.rs:399 `std::thread::spawn`); the constructor arms now/queue/save timers (session.rs:8358-8362) and `tr_peerMgrNew` arms the 500 ms bandwidth timer (peer_mgr.rs:3572, 3686); `tr_rpc_server::new` posts `start_server` when RPC is enabled (rpc_server.rs:2636 -> 2774). The lock is taken only after the call (4652). What actually holds: the caller thread is the only API user (the pointer has not been returned yet), the first timer fire is at least 500 ms after arming, and the queued RPC start reads only the loop registry (rpc_server.rs:2250). `getBandwidthGroup(&mut self)` (session.rs:7276) inside the callee (3649) forms a whole-session `&mut` in that window, ordered only by the timer intervals: the same open window as the constructor's own comment (session.rs:8346, "open race, BUG-98/F-1"). Rewrite 4642 to say exactly that, with the home BUG-98/F-1. Also fix 3602: the caller is `tr_sessionInitWithRPCCallback`, not "the session's constructor", and the session is already shared with the session thread. (The pre-existing body comment at 3649 says "nothing else borrows it during this call"; point it at the contract.) No code change is asked for here: upstream has the same order (session.cc:606-608).

**M3. Unsafe booking is wrong (note "Unsafe booking", DEV row, PLAN entry).** `scripts/count-unsafe.sh` counts `unsafe` keywords, `unsafe fn` included (RULEBOOK §7; D-685 asks for the grep count). Measured on session.rs alone (scratch copies of c637cc2f and 40f32a7e): **287 -> 290, +3**, not +1. Split under D-685: removed 1 (Write's deref block: the obligation is now carried by the caller's existing `&tr_session`, a real removal); moved 0 (the deref blocks inside Read and load stay where they were, so the two call-site blocks are not "moved" sites, they are new); new 4 (2 `unsafe fn` keywords, 2 call-site blocks at 4643 and 6929). Book it that way ("removed 1, new 4, net +3; contract surfaced, not hidden"), and cite the count command and both numbers.

**M2b (part of M2, the load path). The SAFETY at session.rs:6928 says "(the closure completes first)"; it does not.** `Future::wait` (shim/conc.rs:482-485) returns as soon as `set_value` (conc.rs:453-458) has stored the value and its guard is released, which happens inside `set_value`, before the closure returns. So the callee's contract "`loaded_promise` alive until `set_value` returns" (6844) is not shown by the caller: the caller's frame can pop and drop `loaded_promise` (6917) while `set_value`'s `&mut self` is still live (its epilogue). Say what holds (value stored and lock released before the waiter can run; no further access to promise memory after the unlock), and record the remaining window as finding F-3. The clean fix is to move the `Promise` into the closure by value (no third pointer, no stack address); that is a shape change, so it is the COORD's call whether BUG-104 takes it or F-3 gets its own home.

## SHOULD

**S1.** session_load_torrents has no `[deviation: ..]` tag at its changed signature or at the changed call (6846, 6928); the DEV row locator lists only 3708, 4641. Add the tag at 6928 (as at 4641) and add the line to the row.

**S2.** `# Safety` of session_load_torrents (6844): "`session` ... with no other reference to it live" cannot hold for a session other threads use under the lock, and the body itself re-enters it through `tr_torrentNew`. Word it as the outer contract does (tr_sessionLoadTorrents 6913: no reference held by the caller across the call; runs on the session thread) and say that exclusivity comes from that contract in the 6928 SAFETY.

## Test

None warranted. The change is signature/contract only, no behaviour change; all three paths are already run by session tests (tr_sessionInit/SaveSettings: session.rs:8574 and tests/session_test.rs:874, 987; load path: bug102b T8). A compile-only test proves nothing the build does not. The COORD's build is the check.

## Findings outside BUG-104 (not numbered; for the COORD)

- **F-1** init window (pre-existing, upstream order): session.rs:4639-4643 with 3649 and 7276: whole-session `&mut` on the init caller thread while the session thread runs and timers are armed (8246, 8358-8362, peer_mgr.rs:3686) and RPC start may be queued (rpc_server.rs:2636). Ordered only by timer intervals. Home: BUG-98/F-1. Note: RW-19d-reach.md:117 and :139 (branch A106-RD19d) say "before anything is posted ... nothing concurrent"; that is not accurate (timers armed, RPC start posted).
- **F-2** daemon.rs:56-59, 80-82, 98, 859 -> session.rs:4476/4536/3711: `tr_sessionSaveSettings` reads `bandwidth_groups_` through an unlocked whole-session `&` on the daemon main thread while the session thread can push to the same Vec (RPC group-set -> `getBandwidthGroup`, session.rs:7276-7292). Listed in RW-19d-reach.md:47 (A106-RD19d); confirm it has a fix home there.
- **F-3** session.rs:6895/6917/6933 with shim/conc.rs:453-458, 482-485: the waiter can return and drop the stack `Promise` while `set_value`'s `&mut self` is still live (deallocation under a protected reference in SB/TB; benign in machine code). Fix: promise by value into the closure.

## Evidence

- Callers: `grep -rn --include='*.rs' -E 'bandwidthGroupRead|bandwidthGroupWrite|session_load_torrents' .` (target/, upstream/ excluded): 3 call sites, listed above.
- Count: `scripts/count-unsafe.sh <root>` on session.rs at c637cc2f: `287 unsafe 293 SAFETY`; at 40f32a7e: `290 unsafe 296 SAFETY`, rc 0.
- DEV ids: `git show <branch>:DEVIATIONS.md | grep -oE '^DEV session\.6[2-9][0-9]'` over all A106-*, C100-* and port: 627 on A106-B104 and on the five BUG-103 branches; 628 nowhere.
