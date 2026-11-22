# RW-31f S1 fix and S1 part 2: record (C100, worker 100-S1b)

Spec: D-10607; reviews/design-review-addendum.md (M1-M12, binding; M3 = option (a)); RW-31f-design-addendum-S1S2.md;
reviews/code-review-S1.md (K1-K12); design r4. Branch C100-S1 on f118a9f4 (design docs + S0 goldens + S1 part 1).
Commits: "S1 fix" (ev_loop.rs + unit tests) and "S1 part 2" (timer_ev.rs native branches, native golden instance,
bridge-level unit tests, this record). Every run in the Linux container (scripts/dev.sh). Part 1 lands on `port` only
together with part 2 (K3).

## 1. What changed
| file | change |
|---|---|
| ev_loop.rs (S1 fix) | K1 `free` waits (Condvar, no lock) while a callback of the base runs on another thread; `Running::Once` set where an `Activation::Once` is popped, routed through `call` as `Turn::Now` (M10). K2 removal wake (`CoreState::removal_wake`, event.c:2870-2878) in `del`, `free_event`, `set_io_armed(off)`, `remove_watch`; `free` wakes a polling loop; top of pass returns -1 on a freed base. K6 `LoopSched.active: VecDeque<(u64, Activation)>` + `act_seq`, snapshot = boundary. K7 `fan_out_unwound` (catch_unwind + resume_unwind around a fan-out call): rest of the fd front-re-queued with sequence 0, forced MOD of the current fd and the batch's remaining fds. K8 `run_loop` `unsafe fn` (+1), private steps carry "called only from run_loop". K9 (a) once(NULL/zero tv) gets fd -1. K12 wording. Heap `compact` on removal (addendum 1.3). K4 API: `reserve_id`, `arm_timer` (entry `what = PERSIST`, M1), `disarm_timer`, `watch_fd`, `add_io_watch`, `set_io_armed` (always a forced sync, M4), `remove_watch`, `registry_clone` (M12), test hooks `heap_len`, `io_registered`, `set_io_pause/hold`, `epoll_log`, `io_watches`. `Kind { Ev, Io }`; Io rules 1-6; Io turn: no lazy deletion (M2); collected Io entries leave `sources` before one forced sync (M8 b); every bridge-facing fn refuses on a freed core (M6). LOOPS comment states the lock order (M9). |
| timer_ev.rs (part 2; lines inside 476-1105 only; 97 and 127 unchanged) | `Bridge.native: Option<Arc<LoopCore>>`, `poll: Mutex<Option<..>>` (`dispatch_ready` returns on None), `Bridge::new_native`. `for_base`: native key -> `loop_of` BEFORE `BRIDGES` (M9); a dead native key panics "has no live loop" also when a bridge of it is registered (M6, one rule). Native branch at the top of `next_id`, `arm`, `disarm`, `add_source`, `remove_source`, `add_io` (Err: unreachable), `set_armed`, `queued_for_test`, `set_io_pause_for_test`, `set_io_hold_for_test`, `IoWatch::registered_for_test`. IoWatch gains `token_w`; `IoWatch::new`, `set_armed` and `Drop` branch (M8 c: the native Drop removes both entries in one `remove_watch`; `remove_io`'s signature unchanged). The EvTimer closure (+1 unsafe) in `arm`'s native branch with the M7 SAFETY text. Libevent path: every libevent-branch line unchanged except the two `poll` Option lines (646, 898-899). |
| tests/rw31f_golden.rs (append) | `mod native { mod ev (evcompat glob, no extern "C" block: K5), mod loop_cases { include!("rw31f_loop_cases.rs") } }`; `#[path] mod ev_loop_unit` (K11). |
| tests/mod.rs | line `pub mod rw31f_ev_loop_unit;` removed (K11: the file is included by rw31f_golden.rs). |
| tests/rw31f_ev_loop_unit.rs | S1 fix: 6 new tests + the K7 extension of `ev_loop_poll_restored_after_panicking_callback` (listed change of a new, unlanded part-1 test: lines appended after its last assertion, nothing before changed); helpers `add_tv`, `once`, `Block`/`on_block`. Part 2: `mod bridge` with 10 tests. No existing line changed otherwise. |
| LEDGER.csv | the RW-31f S1 row's notes brought to the current state |

Cases files byte-identical: `git diff aeeafeb3 -- crates/libtransmission/src/tests/rw31f_loop_cases.rs
crates/libtransmission/src/tests/rw31f_thread_cases.rs crates/libtransmission/src/tests/rw31f_migrated.rs` is empty.

## 2. Deviations from the addendum text (each with its reason)
1. Native `loop_cases` is included by `include!`, not `#[path = "../../../rw31f_loop_cases.rs"]`: rustc resolves `..`
   through the directory `tests/rw31f_golden/native/`, which does not exist ("couldn't find file"). `include!` keeps the
   file's spans (panic lines name rw31f_loop_cases.rs). M3 (a): no native `rw31f_migrated`, so no nested `rw31f_golden`.
2. `add_io`/`remove_io` have no forwarding branch (one id each cannot carry two entries): the native IoWatch is made and
   dropped by `IoWatch::new`/`Drop` (M8 c names this option); `add_io` returns Err on a native bridge.
3. The S1-part-1 tests were not rewritten to the K11 helpers (no existing test changed); the helpers are used by the new
   tests only, so the tests' unsafe count is 43, not the addendum's estimate 15-20.
4. The M1, M4 and Io-rule tests are in the part-2 commit: they drive EvTimer/IoWatch, which reach a native base only
   through the part-2 bridge branches (the review places them "at S1 p2"); the code they pin is in the S1 fix commit.
5. N mutations whose addendum text survives (sec. 4): L2, L7, F1a, F1g; each golden got a substitute N that kills it.

## 3. Tests and runs
Unit tests (tests::rw31f_golden::ev_loop_unit): 34 = 18 part 1 + 6 S1 fix (K1 x2, K2 x2, K6, M5) + 10 part 2 (K3, M6,
K4 x3, M1, M4, M2, Io rule 5, K2 io). Native goldens (tests::rw31f_golden::native::loop_cases): 23/23 pass (L1-L13 with
L5b: 14; F1a-F1h with F1e-W/F1e-R: 9). rw31f filter: 107 (50 libevent + 23 native + 34 unit).
Final runs, 3 consecutive, command `scripts/dev.sh cargo test -p libtransmission --lib -- rw31f timer_test port02c rw31c
rw31d session_thread watchdir_test lpd_test dht_test`: 438 passed, 0 failed, 7 ignored each
(ci-logs/C100-S1b-final-run1..3.log, 436 s, 436 s, 431 s). Commit 1 alone: ci-logs/C100-S1b-c1-rw31f.log (74/74).
Build/fmt/clippy (`cargo clippy --workspace --all-targets -- -D warnings`)/devcheck: rc 0 (ci-logs/C100-S1b-build.log,
-fmt.log, -clippy.log, -devcheck.log; commit 1: -c1-*.log).

## 4. Mutations (text: ci-logs/C100-S1b-mutations.py; runner ci-logs/C100-S1b-mrun.sh; each applied alone to the
staged file, run, reverted, "reverted: clean vs index"; diff at the top of each log ci-logs/C100-S1b-mut-<id>.log)
Unit tests:
| id | mutation | test(s) | result |
|---|---|---|---|
| K1a | `free` without the wait | both K1 tests | killed |
| K1b | Once popped without the marker | K1 once test only | killed (event test passed) |
| K2a | removal wake skipped | cross-thread free of last fd event | killed |
| K2a-io | the same | removal of last IoWatch | killed |
| K2b | `free` does not wake | free wakes a polling loop | killed |
| K2c | top of pass ignores `freed` | free wakes..., callback frees its own base | killed (both) |
| M5 | `free` waits regardless of thread | callback frees its own base | killed (watchdog 5 s: self-deadlock) |
| K6 | count-based snapshot (part 1 code) | snapshot boundary | killed |
| K7 | unwind guard removed | poll restored (extended) | killed (sibling not run) |
| H2 (K10 re-run) | step 4 only when a callback of the fd ran | ready fd without callback re-armed | killed |
| H6f (K10 re-run) | fan-out marker set in a second section | event_free races fan-out turn | killed |
| H6q (K10 new) | queued: marker set in a second section in `run_active` | event_free races queued activation | killed |
| K3 | for_base native branch removed | dead native key panics | killed (SIGSEGV in the container: libevent event_new on a key) |
| M6 | registered-bridge exception | dead native key with live bridge | killed (should_panic did not panic) |
| K4heap | EvTimer entries in a second heap fired after the first | one heap | killed |
| K4wake | `arm_timer` skips `wake_needed` | EvTimer start from another thread | killed |
| K4wait | `disarm_timer` without the wait | EvTimer drop from another thread | killed |
| M1 | EvTimer entry `what 0` | repeating EvTimer runs again | killed (loop returned 1 after one run) |
| M4 | Io rule 4 (force) dropped (set_io_armed and the sync_fd Io line) | epoll sequences | killed (IoWatch sequence lacks the two MODs) |
| M2add | the Ev add no-op applied to Io | IoWatch re-arm while active | killed |
| M2lazy | lazy deletion applied to Io | the same | killed |
| Io5 | `io_watches` left out of `have_events` | IoWatch keeps loop(0) alive | killed |

N mutations on the native goldens (filter `rw31f_golden::native`, 23 tests):
| golden | N (addendum 7.2 text) | result | substitute (when the text survives) |
|---|---|---|---|
| L1 | `retval = 0` on empty | killed (L1, L7-L10, F1g) | |
| L2 | drop `empty &&` | NOT killed: equivalent mutant here (`run_active(None)` always drains to empty before the check) | N-L2b final drain skipped + ONCE exit ignores the queue: killed (L2, L3, L5, L5b) |
| L3 | `push_front` | killed (L2, L3, L5, L7) | |
| L4 | `fire` before `dispatch_ready_events` | killed (L4) | |
| L5 | loopexit(NULL) as a 0 ms Exit timer | killed (L5, L5b) | |
| L5b | `break` after `got_term` | killed (L5, L5b) | |
| L6 | `push_activation` never wakes | killed (L6) | design 2.3 "wake skipped" (W23, `Waker::wake` not called): killed (L6) |
| L7 | once(NULL) as a 0 ms heap timer | NOT killed: a 0 ms timer armed before the run is due in the first pass (post-poll `fire`, 1 ms slack), so L7 sees the same order and `what`; r4's "one pass late" does not hold on this loop | N-L7b `EV_TIMEOUT` -> `EV_READ` (the S0 mutation on the new code): killed (L7) |
| L8 | `== 0` -> `!= 0` | killed (L1, L6-L10, F1g) | |
| L9 | `fire` skips entries with no fd part | killed (L4, L5b, L8, L9, L12) | |
| L10 | `del` without `wait_not_running` | killed (L10 FAILED, then SIGSEGV in the container) | |
| L11 | `active.clear()` at run entry | killed (L11 and 8 others) | |
| L12 | fire gate removed + `due_by` 30 ms | killed (L12) | |
| L13 | snapshot drain removed | killed (L13, F1f, F1h) | |
| F1a | `sync_fd` with only the last-inserted entry's interest | NOT killed: the union is recomputed at every sync, so the watch's READ returns when the one-shot write event is deleted at its turn (also N-F1a2 "a registered fd keeps its first interest": kills F1c, not F1a) | N-F1a3 a second source of an fd is a second epoll ADD (EEXIST): killed (F1a, F1c) |
| F1b | ascending sort | killed (F1b, F1f, F1g, F1h) | |
| F1c | `remove_fd` DELs although sources remain | killed (F1c, F1d, F1h) | |
| F1d | the same for the watch's removal | killed (F1d) | |
| F1e-W | step 4 MOD READABLE only | killed (F1e-W) | |
| F1e-R | step 4 removed | killed (F1e-R, F1e-W, F1h); "WRITE only" (N-F1e-R2): killed (F1d, F1e-R, F1f, F1h) | |
| F1f | no `fan_seq` bound | killed (F1f, F1h) | |
| F1g | Ev as Io: eager disarm + add test on `inserted` | NOT killed by F1g (kills F1e-R, F1e-W, F1f): the Ev turn's lazy deletion removes B's re-add; r3's eager disarm alone (N-F1g-r3): not killed by F1g, by design (kills F1e-R, F1e-W, F1f) | N-F1g-full = the text + M2's third Io rule (no lazy deletion at the turn): killed (F1g "B pending after its run", F1e-R, F1e-W, F1f) |
| F1h | step 4 only when a callback of the fd ran (= H2 text) | killed (F1h) | |
Addendum texts: 19/23 kill their golden; with the 4 substitutes every golden (23/23) is killed by a distinct N.
T1-T9, T11 and R1-R15/link: S2 (M3 (a)).

## 5. Unsafe (scripts/count-unsafe.sh; before ci-logs/C100-S1b-count-unsafe-before.log, after -count-unsafe.log)
| file | before (f118a9f4) | after | addendum | difference explained |
|---|---|---|---|---|
| ev_loop.rs | 10 | 11 | 11 | +1 `run_loop` unsafe fn (K8); the 6 evcompat decls, 2 C-callback blocks, `EvLoop::run`, alias unchanged |
| timer_ev.rs | 9 | 10 | 10 (S1) | +1 the EvTimer closure block of the native `arm` |
| tests/rw31f_ev_loop_unit.rs | 36 | 43 | "about 15-20" | +7: helpers `add_tv`, `once`, `loopexit_now` (1 each), `on_block` (extern fn), the event_new in the K1 helper, the K7 extension's two (`catch_unwind` run and `lp.run`); the 36 of part 1 kept (no existing test rewritten, sec. 2 item 3) |
| rw31f_golden.rs | 0 | 0 | 0 | native adapter has none; loop cases counted once in their own file (14, unchanged) |
TOTAL 2004 -> 2013 (production +2, tests +7). Every unsafe has its SAFETY line; the script exits 0. D-10603: the loop
entries and `run_loop` are `unsafe fn` because they enter the loop under the loop-thread contract; the timeval fns
because they read caller pointers.

## 6. Items for the S1 code review and S5
- M7 (D-685, pre-existing): `Bridge::arm(id, timer: usize, ..)` is safe but its soundness needs `timer` = the root
  pointer of the EvTimer of `id` (both callers: EvTimer::start). Stated above `arm` and in the closure's SAFETY; no
  count change. Candidate narrowing (take the pointer from `&EvTimer`) left to RS-05/A94 with BUG-95.
- DEV for S5: ev_loop row: K9 (b) (fd once with a tv returns -1; event.c:2086, 2098) and the -1 return of a loop whose
  base was freed; timer_ev.007 sub-item (M8 a): the `fan_seq` bound applies to Io entries (today's bridge fires any armed
  direction); timer_ev.004/.005/.007/.008 move to ev_loop.rs lines.
- M11: timer_ev.rs:332 "[no-equivalent: ... see Bridge::fire]" goes stale when S2 deletes `fire` (outside the granted
  lines): S5 records it or the COORD grants the comment line.
- r4 2.3 delta (K2): the producers of invariant W now include the removal of the last inserted fd part or IoWatch and
  `event_base_free`.
- Lock order: LOOPS and EV_KEYS are taken with no other lock held; `Bridge::for_base` calls `loop_of` before BRIDGES.
