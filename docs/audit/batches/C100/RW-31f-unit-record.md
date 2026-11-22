# RW-31f unit record: the Rust event loop replaces libevent (cell C100, COORD 104, worker 104-S5)

Chain head 54269df7 (S0-S4d) on port 34b6d4e3. Design: RW-31f-design.md r4 (this directory; accepted D-10605). Stage
records: S0-goldens.md, S1-native.md, S2-record.md (with "S2 review fixes (104-S2f)"), S2-mutations.md, S3-record.md,
S4a-record.md, S4b-record.md, S4c-record.md, S4d-record.md. Records of this stage S5: DEVIATIONS.md (CORRECTION lines),
this file, LEDGER.csv, PLAN-units-rewrites.md / -rustify-dc.md / -unsafe.md / -bugs.md (BUG-95). No code changed in S5.

## 1. Stages, commits, acceptance

| stage | what | commits | acceptance | runs |
|---|---|---|---|---|
| design | r1..r4, reviews 1-3, addendum S1/S2 | 6dec95f7, aa512b40, 90a6d9cd, 6aeccf6c, 7d135d92 (+ reviews) | D-10600, D-10601, D-10603, D-10605, D-10607 | |
| S0 | goldens on the libevent driver (L1-L13, F1a-F1h, T1-T9/T11, R1-R15, 2 link tests migrated) | 6230e014 (S0), cde5ffa6 (S0b), fb84fd42 (S0c) | D-10602 | 50 tests; base 9/9 runs; mutations killed per S0-goldens.md |
| S1 | `ev_loop.rs` (LoopCore, EvLoop, evcompat) beside libevent; bridge native branches; native L/F instance | 02ea2512, 62050cf7, bb7959c4; rebased logs b32daba9 | D-10607, D-10609 (review 65c004b6 ACCEPT) | rw31f 107/0/0 x3 |
| S2 | the flip: session thread, daemon, difftest, every user on the Rust loop; libevent path of the bridge and evthread callbacks deleted | 713eb94c, c776ca25, daf0d8d5, mutations c750f16a, fixes f1f41515 (logs 72608df6) | D-10610, D-11000 (review 104-RV2 ACCEPT) | workspace 2337/0/12 once; rw31f 85/85 x3; mutations 26 distinct, T 10/10, R 15/15 |
| S3 | `tr-libevent-sys` leaves the workspace (non-member crate, own [workspace] and Cargo.lock) | 1f31964c, 2492e52f, fcb928d9 | D-11001 (review 104-RV3 ACCEPT) | workspace 2334/0/12; crate tests 3/3 |
| S4b | RS-12 driver spots: tr_udp `on_readable`, tr_lpd closure calls `onCanRead` | 08b62a2e, 40fb96c2, 56e35fb0 | D-11002 (104-RV6, RV7 ACCEPT) | tr_udp 10/0/0; lpd 13/0/3; rw31f 88 |
| S4a | daemon main loop native (status tick on EvTimerMaker, signal watch as AssertSend FdWatch, `SigGuard::new` key check) | 6ed2837b, d3236763, bfb57f65 | D-11002 (104-RV4, RV5 ACCEPT) | daemon 29/0; timer 65/0/2 |
| S4c | session loop registry (R1, RW-19 item 3 run/queue/lock part, base without the session) | afb5d286, 7622f1c4, 01427766, ed259640, ff162a2f | D-11003 (104-RV8, RV9 ACCEPT) | session_thread 37, rw31f 92, rw31c_/rw31d_ 243/0 |
| S4d | getaddrinfo users on `sys_getaddrinfo_bytes` / `sys_gai_strerror`; Miri seam in `get_nodes_from_name` (D-10608) | 42ab8c01, 6537e912, 54269df7 | no acceptance line yet (part 2, the BUG-96 tests under Miri after B101, is open: D-11003) | rw31f 100/0/0; announcer_udp 25; dht_test 19 |
| S5 | records | this branch (C100-S5) | | devcheck 0 findings |

Open before the unit closes (COORD): the S3 checkpoint of D-10600 Q4 and the final full G-set over S0-S5 (G0, full ASan,
hang loops 90, daemon loops 390, race 500, close 300, W22 50/50) on the rebased chain; S4d part 2; the decisions of
sec. 8. Miri harness leak: see D-11004.

## 2. Unsafe, before and after (scripts/count-unsafe.sh; measured by S5 on port 34b6d4e3 and on 54269df7, per file)

Production and test split from each stage record. Design column = the r4 table (D-10603).

| file | base 34b6d4e3 | head 54269df7 | delta | production / tests | design r4 |
|---|---|---|---|---|---|
| ev_loop.rs (new) | 0 | 11 | +11 | +11 / 0 (S1 record sec. 5: 10 at part 1 plus 1 for `run_loop` unsafe fn, K8) | +9 |
| session_thread.rs | 21 | 9 | -12 | -17 / +5 (S2: 21 -> 4; S4c tests 4 -> 9, registry adds none) | -17 |
| timer_ev.rs | 9 | 6 | -3 | -3 / 0 (S1 +1 to 10, S2 -4) | -3 |
| utils_ev.rs | 7 | 3 | -4 | -4 / 0 | -4 |
| daemon_posix.rs | 14 | 10 | -4 | -4 / 0 | -4 |
| daemon.rs | 23 | 19 | -4 | -4 / 0 (S4a D1: the status closure's `&*rt` +1) | -5 |
| tr_lpd.rs | 12 | 16 | +4 | -2 / +6 (S4b test module after RV6) | -2 |
| tr_udp.rs | 12 | 15 | +3 | -1 / +4 (S4b: `if let` for dht_ merges two blocks) | 0 |
| session.rs | 261 | 258 | -3 | -3 / 0 (queue, run, tr_sessionClose assert, the optional site taken) | -2 (-3 optional) |
| rpc_server.rs | 8 | 5 | -3 | -3 / 0 | -3 |
| peer_io.rs | 41 | 40 | -1 | -1 / 0 | -1 |
| announcer_udp.rs | 13 | 9 | -4 | -4 / 0 | -7 with tr_dht |
| tr_dht.rs | 44 | 39 | -5 | -5 / 0 | (see above) |
| sys_net.rs | 28 | 30 | +2 | +2 / 0 (the list walk and `sys_gai_strerror` move the blocks here) | 0 |
| tests/rw31f_ev_loop_unit.rs | 0 | 43 | +43 | 0 / +43 | about +6 |
| tests/rw31f_loop_cases.rs | 0 | 14 | +14 | 0 / +14 | (S0 about +50) |
| tests/rw31f_migrated.rs | 0 | 32 | +32 | 0 / +32 | |
| tests/rw31f_thread_cases.rs | 0 | 1 | +1 | 0 / +1 | |
| TOTAL | 1948 | 2015 | +67 | **production -38, tests +105** | -39 / about +57 |

Per-stage totals from the stage records: S1 2004 -> 2013 (production +2, tests +7); S2 2050 -> 2025 (-25);
S4b 2025 -> 2032 (-3 production, +10 tests incl. the RV6 module); S4a 2025 -> 2017 (-8); S4c 2024 -> 2022
(production -7, tests +5); S4d 2022 -> 2015 (-7). Production -38 is inside the design range -36..-46 (-39 expected).
Tests +105 is above the design's +57 (range +45..+70): S0 goldens +47 (design about +50), S1 unit tests +43 (design
about +6: the 36 tests of S1 part 1 were written before the K11 helpers and keep one block per call, no existing test was
rewritten, S1 record sec. 2 item 3 and sec. 5), S4 test modules +15. No test was removed or weakened. Every `unsafe`
has its SAFETY line (the script exits 0).

Loop entries and timeval functions are `unsafe fn` (D-10603, G1/G2): `event_base_loop`, `event_base_dispatch`,
`EvLoop::run` and the private `run_loop` enter the loop under the loop-thread contract (the caller is the thread that
may run the base's callbacks, design sec. 2.1); `event_new` and `event_base_once` store a C callback and argument that
must stay valid for the callback's calls; `event_add` and `event_base_loopexit` read a caller `timeval` pointer. They
are `unsafe fn` because they take raw pointers under a contract the type system cannot check, not because they hide
undefined behaviour of the loop itself; the unit's counted `unsafe` includes those 6 declarations plus 2 callback
blocks, and the tests and the daemon keep `unsafe {}` blocks around calls (the crates allow `unused_unsafe`), so the
tests figure is not read as a regression of the production figure. Safe evcompat functions (keys only, a miss returns -1
or does nothing): `event_base_new`, `event_base_free`, `event_base_got_exit`, `event_base_got_break`, `event_del`,
`event_free`, `event_active`, `event_pending`, and the safe loop-owner API (`once_now`, `loopexit`, timers, watches).

## 3. UPSTREAM_BUGS

No new row and no change: no concrete upstream misuse was found. The upstream faults met are already recorded
(UB-daemon-001, UB-peer_mgr-001) and their DEV rows say the Rust mechanism. The soundness gap of the safe timer API is
port-only: BUG-95 (D-10604), plan entry in PLAN-units-bugs.md.

## 4. Test lines changed (D-10600 Q2; proof ci-logs/C100-S2-test-diff.log)

14 import lines and 2 path-qualified type lines of existing tests changed; every body is byte-identical. Reason of all
16: the crate `tr-libevent-sys` leaves the workspace (design 3.6), so the name comes from `crate::ev_loop::evcompat`
(same item names).

| line | change |
|---|---|
| timer_test.rs:16, port02c_timer_regress.rs:25 (rustfmt moved it to 11), port02c_ev_adapter.rs:5, test_fixtures.rs:33, watchdir_test.rs:37, dht_test.rs:57, announcer_udp_test.rs:52, handshake_test.rs:45, rw31c_bridge_io.rs:12 (-> 4), rw31c_listener.rs:17 (-> 4), rw31c_peer_io.rs:23 (-> 7), rs03_peer_wire_golden.rs:19 (-> 6), rw31d_conn_core.rs:20 (-> 7), bug83_regress.rs:14 (-> 7) | `use tr_libevent_sys..` -> `use crate::ev_loop::evcompat..`: 14 import lines |
| watchdir_test.rs:220, lpd_test.rs:217 | `tr_libevent_sys::` -> `crate::ev_loop::evcompat::`: 2 path lines |

Also changed by S2 (new tests of S1, unlanded before; S2-record sec. 2): rw31f_ev_loop_unit.rs `lt` identity, K3/M6
asserted on `Bridge::for_base`, M6 gains the P5 refusals; rw31f_golden.rs adapter (import flipped, `extern "C"` block
and the S1 `native` module removed; cases files byte-identical); one new test `ev_loop_once_null_from_callback_runs_in_same_pass`.
The S0b changes of existing S0 tests are in S0-goldens.md "Changed lines of existing tests". No existing test line
changed in S3, S4a-S4d (S4a, S4b, S4c, S4d records: "no existing test changed"; the in-crate daemon tests are
byte-identical to 72608df6).

## 5. evbuffer: "no counterpart" (D-10602)

`link::evbuffer_round_trip` (migrated into rw31f_migrated.rs `mod link`, same name and round-trip assertions) tests the
`Vec<u8>` model of rpc_http.rs:13-14. Its two C checks, the null pointer check and `add == 0`, have no counterpart: a
`Vec` cannot be null and `push` cannot fail. The note with the C lines (link.rs null check; buffer.c 366-368 and
1734-1743, which make them fail) stands above the test (rw31f_migrated.rs:1656-1688 area). The original stays
byte-identical in the separate crate (3/3 under the documented command).

## 6. link.rs tests and counterparts (S3-record sec. 6)

- `evbuffer_round_trip` and `evhttp_new_succeeds` (crates/tr-libevent-sys/tests/link.rs) are migrated (D-10600 Q3):
  `link::evbuffer_round_trip` (rw31f_migrated.rs:1688) and `link::evhttp_new_succeeds` (:1736), 17/17 with the R tests.
- `zero_timeout_timer_fires_once` (link.rs:26) continues as golden L9 `l9_zero_timeout_timer_fires_once`
  (rw31f_loop_cases.rs:434; pointer at rw31f_migrated.rs:9); body byte-identical apart from SAFETY lines. This is the
  move record of L9.
- Workspace tests 2337/0/12 -> 2334/0/12 = exactly these three; all three also run in the crate (3/3) under
  `scripts/dev.sh cargo test --manifest-path crates/tr-libevent-sys/Cargo.toml`. Final fate of the crate: DC-04.
- `shim::Mutex::lock_raw/unlock_raw` and `raw_lock_unlock_across_calls` stay (D-10600 Q3; DC-02 candidate if left without
  production callers). S2 deleted only `RecursiveMutex::lock_raw/unlock_raw/try_lock_raw` (shim/conc.rs 285-294, their
  only users were the evthread callbacks).

## 7. Notes

- T11 bound (S0-goldens.md finding 6): design r2 said each round fires within 50 ms x k; with the other rw31f tests
  running, 0-1 round in 10 000 is 50-130 ms late (CPU contention, not a lost wake-up; alone worst 7.3 ms). The bound per
  round is 1 s x k (recv_timeout); rounds over 50 ms x k are counted and printed; a lost wake-up costs the far timer's
  30 s, so the S0 killing mutation (event.c:2760) fails at round 0; on the new loop K10a fails T11 at round 39 and K10b at round 1 (S2-mutations.md).
- u10d (D-10611): `tools/u10d/Cargo.lock` lost only `cmake` and `tr-libevent-sys` (18 lines). The lock was already stale
  before S3: a full offline regeneration adds 20 packages (ci-logs/C100-S3-u10d-regen-check.log). Full regeneration is a
  final project step, not done in this unit.
- S2 mutation finding (S2-mutations.md, D-11000): no golden pins the bad-combination `-1` of `event_base_once` on its own
  (ev_loop.rs:1576 at 54269df7, the final `else { -1 }`): mutating it to 0 survives R4 because R4's bad call passes a NULL
  callback, which the NULL-callback check (ev_loop.rs:1534) refuses first. R4 is killed by the substitute N-R4b instead.
  A test with a non-NULL callback and no fd, no timeout and no read/write bits would pin it (S2-record candidate for the
  next owner of ev_loop.rs tests).
- Miri harness leak (D-11004): pre-existing; shim/gtest.rs:638-641 `begin()` Box::leak (TestInfo + 2 CStrings, since c935086b) shows as 3 leaked allocations in gtest fixture tests that now finish under Miri; scripts/miri.sh:62 marks '1 passed' clean before a leak check; proposed home test harness (track A); not caused by RW-31f.
- S4d part 1 accepted D-11004 (code review 104-RV10 ACCEPT); part 2 (BUG-96 tests under Miri) after B101 lands.
- Cross-thread blocking under a lock (PD-7 (4)): one site, bounded (X2 of the S2 cross-thread drop review):
  peer_io.rs:1112 (session lock) then `close()` at :1122 -> peer_io.rs:1245 drops the IoWatch, whose `remove_watch` waits
  while the loop thread runs one of the watch's turns. The turn finds the io's strong count 0, its `weak.lock()` fails and
  it returns without taking a lock (peer_io.rs:1194-1201; `call` takes only the event's own `cb` mutex, ev_loop.rs:540; line numbers of the review at daf0d8d5);
  test builds run the io pause/hold hooks first so a test can stretch the wait. Pre-existing (the RW-31c bridge's
  `remove_io` waited the same way), not widened by RW-31f.
- RES-1 / BUG-95 (D-10604, D-10605): the safe timer API takes non-Send closures from any thread; callers listed in the
  BUG-95 entry. RW-31f rewords the loop-thread contract and the session SAFETY text (names the captures) and does not
  widen the gap.

## 8. S5 follow-up list (not done in S5: code or text outside the records)

Stale comments and small clean-ups (all outside the stage grants, no behaviour):
- webseed.rs:280-289 (`run_in_session_thread`: the SAFETY text says "it and its `session_thread_` are live") and
  webseed.rs:649 (doc of the curl-thread data callback: "the hand-off uses only the session's `session_thread_` field,
  through a place"): since S4c the hand-off goes through the session loop registry by address and reads no session field.
- daemon.rs "libevent" wording, as found at 54269df7: :3 ("every libevent/signal callback"), :821 (the daemon.258 anchor
  comment), :1006 ("its address is handed to libevent (status event, poll-fd callback)"), :1080 ("libevent calls this
  exactly once", test shim), :1127 ("libevent's coarse monotonic clock"); and "poll-fd callback" at :183 and :197
  (StopHandle docs: it is the signal watch now). The COORD's line list (daemon.rs:3, 633-634, 988, 1062, 1109) does not
  match these text lines; :1098-1109 is the test thread (`tr_evthread_init` call, `event_base_once`, `base.dispatch()`):
  the comment "As start() does" there still treats `tr_evthread_init` as having an effect (it is a no-op since S2).
- daemon.rs:1105 `let zero = libc::timeval{..}` and its SAFETY line (test, "base is live; send_addr reclaims arg exactly
  once") are accurate; if the COORD meant a different line it is not found by the text "stale" here.
- rpc_http.rs:13038 `[gap: Rust-only] evutil_gai_strerror ... needs an unsafe C-string read`: now calls
  `sys_net::sys_gai_strerror` (S4d record sec. 4; evutil.c native branch is `gai_strerror`).
- rpc_server.rs:635: the doc above `debug_assert_session_thread` says the check reads `session_thread_` and "would fail"
  after the join; with the registry it is skipped after the join (S4c sec. 8).
- tr_udp.rs:23 `use std::ffi::{c_short, c_void};` keeps an unused `c_short` (S4b sec. 1; `unused_imports` is allowed).
- timer_ev.rs:333 `[no-equivalent: ... see Bridge::fire]` points at a deleted function (S1 M11).
- session.rs `tr_session::am_in_session_thread` (:1909 in S4c) still reads the field; `WebMediator::run` SAFETY text
  ("session_ is live") untouched (S4c sec. 8).
- docs/phase4/miri-list.md row M-01 (`tr_udp.rs` `event_callback`, "not runnable: libevent calls event_callback ...
  dht_test x12"): its status is stale since S2 (callback is `on_readable` called by a closure; the dht tests run under
  Miri; S4d: DhtTest_usesBootstrapFile, initsWithCorrectSockets and the new numeric-host test "1 passed", no UB).
- DEV rows waiting for code anchors and withdrawals blocked by anchors: sec. 9.
- RW-19c wave 2 reserved lines in tr_lpd.rs are now 545-551, 627-651 and 1352 (S4b removed two import lines before them,
  content untouched; B101's entry names 546-652 and 1353 at 520bd0f3). The same entry needs the C100 items below.
- S4d part 2 (after B101 lands): the BUG-96 tests `DhtTest_BUG96_callbackInsidePeriodic` and `..InsideSearch` run under
  Miri and in scripts/miri.sh (`dht_test` is already in DEFAULT_MODULES; no `cfg!(miri)` early return).

RW-19c: B101 wrote the entry "RW-19c per-call session context in the mediators and the announcer" (branch B101, commit
9cfddafc, PLAN-units-rewrites.md:197). It is not in this branch's base, so S5 does not duplicate it (a second heading
would conflict on merge). C100 items for it, to be added as one line under that entry after the merge:
"- Adds (C100, D-10600 Q1): items 1, 12 and the data part of item 3 (the texts moved from RW-19, entry RW-19 above) are
this unit's; RW-31f is the prerequisite and has landed the registry (SessionLoops, S4c: run/queue/lock part of item 3
done, R1 closed); tr_lpd.rs reserved lines are 545-551, 627-651, 1352 after RW-31f S4b."
RW-19 itself carries a C100 status line (this branch).

## 9. DEV rows: what S5 could write and what waits for a code anchor

devcheck ties every active row to a `// [deviation: <id>]` tag in the row's .rs file, and refuses a withdrawn row whose
tag is still in the code. S5 may not change code, so:

Written (DEVIATIONS.md, CORRECTION lines, commit e68d4d60): session_thread.003 (reworded, withdrawal blocked),
.005, .012; timer_ev.004, .005, .007, .008; utils_ev.001/.002, .003 (reworded, withdrawal blocked); daemon.257, .258
(reworded, withdrawal blocked), .208, .209 (dead paths, reworded, not withdrawn); daemon_posix.006 (incl. the
`SigGuard::new` `EINVAL` check of design sec. 6 and the `EIO` on errno 0 departure of RV4); tr_udp.201 (incl. the
`on_readable` row of S4b); tr_lpd.017; announcer_udp.210/.211; tr_dht.005. (session_thread.002 was withdrawn earlier.)
The design's "new" rows for tr_evthread_init (session_thread.003), the drain order (.012), the udp/lpd closures
(tr_udp.201, tr_lpd.017) and the SigGuard check (daemon_posix.006) are carried by these corrections.

Withdrawals blocked by an anchor (a code commit removes the tag, then the line `WITHDRAWN <id> | <reason>` is added):
session_thread.003 (tag session_thread.rs:211), utils_ev.003 (utils_ev.rs:65), daemon.258 (daemon.rs:821).

New rows that need a new tag (id proposed; row text final; the tag goes on the line named, then the row is appended to
DEVIATIONS.md; locators checked against upstream). Missing anchors:

| id | file | where to put `// [deviation: <id>]` |
|---|---|---|
| session_thread.014 | session_thread.rs | above `ActiveEvent::new(` (~:383) |
| session_thread.015 | session_thread.rs | above `fn make_event_base` (:315) |
| session_thread.016 | session_thread.rs | above `static SESSION_LOOPS` (:793) |
| session.615 | session.rs | above `queue_session_thread` (:1944) |
| rpc_server.271 | rpc_server.rs | above the `EvTimerMaker::new(...)` of start_retry_timer (:2140) |
| peer_io.129 | peer_io.rs | above `let lock = unsafe { tr_session::unique_lock(...` (:1112) |
| timer_ev.009 | timer_ev.rs | above `fn find` (:513) and X3 note at `self.is_running_ = true;` (:216) |
| ev_loop.001-.006 | ev_loop.rs | above `pub mod evcompat` (:1368) (001 subset, 002 keys), `event_new` (:1501) (003), `event_base_got_break` (:1489) (004), `event_base_loopexit` (:1466) (005), `event_base_once` (:1532) (006) |
| announcer_udp.604 | announcer_udp.rs | above the `sys_getaddrinfo_bytes` call (:1794) |
| tr_dht.035, tr_dht.036 | tr_dht.rs | above the `sys_getaddrinfo_bytes` call and above `#[cfg(miri)]` (:1424) of get_nodes_from_name |

Row texts (one line each in DEVIATIONS.md; shown here wrapped is not allowed, so each is one line):

```
DEV session_thread.014 | crates/libtransmission/src/session_thread.rs | 383, 600 | replaced-library | libtransmission/session-thread.cc:211, libtransmission/session-thread.cc:248-259 | RW-31f S2: the session thread runs the Rust loop (ev_loop.rs) instead of libevent: the work event is an `ActiveEvent` holding a Weak of the shared state and `queue` activates it (upstream event_active(work_queue_event_)); `event_base_once(evbase, -1, EV_TIMEOUT, ToggleLooping, this, nullptr)` is `ev_loop::once_now(key, closure)` (a NULL tv is an immediate activation); the two `event_base_loop` calls (EVLOOP_NO_EXIT_ON_EMPTY, then 0) are the loop's run, kept as two calls; `event_base_loopexit(base, nullptr)` is `loopexit()`, an immediate Exit activation; the order of the thread body and of the destructor is kept.
DEV session_thread.015 | crates/libtransmission/src/session_thread.rs | 315 | p6-fix | libtransmission/session-thread.cc:138, third-party/libevent/event.c:1925, third-party/libevent/event.c:2059-2060 | RW-31f S2 (K9 rule): make_event_base panics with a message, on the constructing thread before the session thread is spawned, when the event loop cannot be created (epoll instance or waker eventfd: descriptor or memory exhaustion). Upstream: event_base_new returns NULL and the null base is passed on; event_base_once(NULL) returns -1 (event.c:2059-2060) and event_base_loop(NULL) dereferences the null base (event.c:1925) on the session thread, a crash (undefined behaviour) while the constructor waits for is_looping_. The port chose a clean panic over reproducing the crash.
DEV session_thread.016 | crates/libtransmission/src/session_thread.rs | 793 | p6-fix | libtransmission/session.h:580-593 | RW-31f S4c (R1, BUG-94 S10 residual): a process-wide session loop registry (SESSION_LOOPS: session address -> work event, base, session mutex, shared state) is registered first in the session constructor, before anything can queue; queue/run/event base/thread id/unique_lock of a session are looked up by address and never read the session's `session_thread_` field, which the curl thread used to retag (`&mut session_thread_`) while the session thread held the session. Drop order: loopexit, join, registry removal (also when the thread panicked, before the panic is resumed), work event freed, drain. Upstream reads session->session_thread_ from the curl thread and races tr_sessionClose.
DEV session.615 | crates/libtransmission/src/session.rs | 1944, 1957, 2019 | p6-fix | libtransmission/session.h:580-588, libtransmission/session.h:616 | RW-31f S4c (R1): queue_session_thread and run_in_session_thread go through SessionLoops by the session address (the pointer is a key, never dereferenced); a registry miss (the curl thread racing tr_sessionClose) drops the closure unrun on the calling thread after the registry lock is released and logs a debug line (upstream: use after free); run on the session thread is inline, elsewhere queued; unique_lock clones the session mutex from the registry first and falls back to the field read only while the session is under construction or destruction (0 misses measured over 311 tests).
DEV rpc_server.271 | crates/libtransmission/src/rpc_server.rs | 2140 | compile | libtransmission/rpc-server.cc:706-713 | RW-31f S4c (F12): start_retry_timer is made by a fresh `EvTimerMaker` on the session's base (looked up through the registry), not by `session->timerMaker()`; the session's maker is an `EvTimerMaker` on the same base (session.rs:8416), so it is the same timer. A test that put a different TimerMaker into `timer_maker_` would not reach this timer; none does (grep in S4c-record sec. 6).
DEV peer_io.129 | crates/libtransmission/src/peer_io.rs | 1112 | p6-refactor | libtransmission/peer-io.cc:184 | RW-31f S2 (cross-thread drop review X2, pre-existing, not widened): tr_peerIo::drop takes the session lock (unique_lock) and then drops the IoWatch, whose `remove_watch` waits while the loop thread runs one of the watch's turns: a blocking wait under a lock. Bounded: such a turn finds the io's strong count 0, its weak.lock() fails and it returns without taking a lock; the RW-31c bridge waited the same way. The one such site (PD-7 (4)).
DEV timer_ev.009 | crates/libtransmission/src/timer_ev.rs | 513, 216 | p6-refactor | libtransmission/timer-ev.cc:122-131 | RW-31f S2 (F12): EvTimer::new_raw, FdWatch::new and IoWatch::new on an unknown or freed base: `Bridge::find` returns None, so the timer never starts and no watch is made (the previous code panicked on a dead key). A timer made while its base was live and started after the base was freed is not armed (no entry, no closure) but `start` still sets is_running_, so isRunning() reports a timer that never fires; no production path starts a timer after its base is freed (the session base is freed last, after every owner's teardown).
DEV ev_loop.001 | crates/libtransmission/src/ev_loop.rs | 1368 | replaced-library | third-party/libevent/event.c:520, third-party/libevent/event.c:1923 | RW-31f S1: evcompat is the subset of event2 that the daemon, difftest and the tests use, not libevent: event_base_new/free/loop/dispatch/loopexit/got_exit/got_break, event_new/free/add/del/active/pending, event_base_once. Not provided (no caller): event_assign (needs caller storage of struct event), event_base_loopbreak, priorities, event_active_later_, fd timeouts, signals, EV_ET, EV_CLOSED, evbuffer, evhttp, evutil C functions.
DEV ev_loop.002 | crates/libtransmission/src/ev_loop.rs | 1368 | replaced-library | third-party/libevent/event.c:520, third-party/libevent/event.c:2208 | RW-31f S1: event_base_new and event_new return keys (std::ptr::without_provenance_mut(KEY_BASE | id), id from a process-wide counter, never reused; KEY_BASE = 1 << 62) instead of heap pointers; a key is never dereferenced (event_base and event are zero-sized `!Send` types, so a reference to one covers no bytes) and a stale key is a registry miss (-1 or nothing). Upstream returns the address of the allocated struct.
DEV ev_loop.003 | crates/libtransmission/src/ev_loop.rs | 1501 | replaced-library | third-party/libevent/event.c:2208, third-party/libevent/event.c:2484 | RW-31f S1 (G10): event_new returns NULL (with a debug log) for EV_SIGNAL, EV_ET or EV_CLOSED or a None callback (libevent accepts them; the subset has no backend); event_add with a non-NULL tv on an fd event returns -1 (read/write timeouts are not in the subset); event_pending never reads or writes tv (libevent writes the timeout into it, event.c:2397-2402). No caller uses these.
DEV ev_loop.004 | crates/libtransmission/src/ev_loop.rs | 1489 | replaced-library | third-party/libevent/event.c:1895 | RW-31f S1: event_base_got_break always returns 0 (event_base_loopbreak is not provided).
DEV ev_loop.005 | crates/libtransmission/src/ev_loop.rs | 1466 | replaced-library | third-party/libevent/event.c:1844 | RW-31f S1 (G10): event_base_loopexit with a non-zero tv sets got_exit when its Exit activation runs, later in the same pass, not in the timer callback as libevent's event_gotterm; no caller reads it during a pass. loopexit with a NULL tv is an immediate Exit activation.
DEV ev_loop.006 | crates/libtransmission/src/ev_loop.rs | 1532 | replaced-library | third-party/libevent/event.c:2086, third-party/libevent/event.c:2098 | RW-31f S1 (K9 b): event_base_once on an fd with a tv returns -1 (a timeout on an fd once is not in the subset), and a loop of a freed base returns -1 at the top of a pass; a once with a NULL tv gets fd -1 as evtimer_assign (event.c:2074).
DEV announcer_udp.604 | crates/libtransmission/src/announcer_udp.rs | 1794 | p6-refactor | libtransmission/announcer-udp.cc:872-896 | RW-31f S4d: the addrinfo hints, the `addrinfo*` list and its freeaddrinfo/unique_ptr live in sys_net::sys_getaddrinfo_bytes; the caller gets the list's addresses as sockaddr_storage copies in list order and converts them with tr_socket_address::from_storage (net.024's safe form of from_sockaddr); the list is freed before the addresses are used, not at scope end; a null ai_addr gives None (as from_sockaddr(nullptr); glibc and macOS never return one).
DEV tr_dht.035 | crates/libtransmission/src/tr_dht.rs | 1424 | p6-refactor | libtransmission/tr-dht.cc:568-596 | RW-31f S4d: the same as announcer_udp.604 for get_nodes_from_name: hints, list and freeaddrinfo in sys_net::sys_getaddrinfo_bytes, addresses converted with from_storage, list freed before use; name is read once with CStr::from_ptr (the `*const c_char` parameter is kept).
DEV tr_dht.036 | crates/libtransmission/src/tr_dht.rs | 1424 | test | libtransmission/tr-dht.cc:576 | RW-31f S4d (D-10608): a #[cfg(miri)] seam in get_nodes_from_name replaces the getaddrinfo call: a numeric host gives its one address (std-based tr_address::from_string, no FFI), any other name succeeds with no address (no warning, no gai_strerror); production builds never compile it, so DhtTest_usesBootstrapFile keeps its bootstrap node under Miri.
```

Not written as rows, by design: `tr_evthread_init` (carried by session_thread.003), the BUG-95 gap (a plan entry, not a
deviation, D-10604), RES-1 (same), `EventBase::is_this_threads`/`THREAD_BASES` (Rust-only helper, carried by
daemon_posix.006), S4a D1 (the status closure's `&*rt`: a SAFETY text, no behaviour change), S4c D1-D6 (record-only
departures: field type, trait method, registration line, test hook, instrumentation, `SessionPoster` without a
`loop_thread` field).
