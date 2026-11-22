# RW-31f design r4: flip the driver; drop evthread; `tr-libevent-sys` leaves the workspace (C100, worker 100-D4 opus; no code)

r4 answers design review 3 (`docs/audit/batches/C100/reviews/design-review-3.md`, H1-H7, ACCEPT WITH CHANGES) as each
"Required" says, and applies D-10603 (Q-E vendor recipe; the unit record's statement on the `unsafe fn` loop entries
and timeval functions with per-file counts). r3 was 13c7a7e1 (worker 100-D3). New and changed goldens carry "r4" in
sec. 3.2 and Appendix C, for the S0b worker.

## r3 -> r4 changes

| finding / ruling | what changed | section |
|---|---|---|
| H1 (major) loop-thread contract not dischargeable; session SAFETY false | (a) contract reworded to what the caller can check: "every callback registered on this base may be run on the calling thread (what it captures may be used there), and no other thread runs the base at the same time"; (b) the session SAFETY notes say what the session callbacks capture (`this: *mut tr_session`, used under tr_session's session-thread contract; no thread-bound state), not where they were made (the timers of session.rs:8446-8450 are made on the constructor's thread); (c) residual RES-1 recorded: `Timer` callbacks are `!Send` and registered by safe code on any thread; home: per OWNER (COORD asks), Q-F; (d) the claims "the unsafe entry keeps the obligation in unsafe code" and "no obligation moved into a safe wrapper" qualified | 2.1, 2.6, 4 S2, 6, 7 |
| H2 (major) level re-arm skipped when a ready fd runs no callback | step 4 runs once for every ready fd entry of the batch after its fan-out, whether or not a callback ran (fd+token check unchanged); golden F1h (r4) | 2.4, 3.2, App. C |
| H3 (minor) F1g N not killed | N = eager disarm AND the `event_add` no-op test on `armed` only (IoWatch `set_armed` rule); the S1 worker records the run | 3.2, App. C |
| H4 (minor) F1e READ half unkilled | F1e split into F1e-W and F1e-R; F1e-R: old code `EPOLLET` on the read registration (epoll.c:284-285, `read_change`), N: step 4 removed | 3.2, App. C |
| H5 (minor, D-685) safe wrappers that enter the loop | every safe fn that enters a loop listed with its discharge (`EventBase::dispatch`, `session_thread_func`, `waitFor__3`, `run_loop`, the watchdir fixture, the rw31f `run` helper, lib_dht `run`); `SigGuard::new`: runtime check (thread-local key set filled by `EventBase::new`, checked in `SigGuard::new`, `Err(EINVAL)` on a foreign key; no signature change, no unsafe) | 2.1, 2.8, 5 |
| H6 (minor) check and running marker in one section | rule written for the Ev fan-out, `Activation::Event`, once callbacks and `TimerTarget::Event`: existence/`active` check, `res` take, marker set and callback clone in ONE `state` section; the callback runs on a clone; S1 unit test added | 2.2, 2.4, 3.5 |
| H7 (minor) accounting | daemon.rs -5 (the kept `#[cfg(test)]` extern C decl stays in daemon.rs's per-file count), S4a -9; tr_udp 0 (the `watch_udp_socket` block stays for the `on_readable` call), S4c -6; production about -39; per-stage and per-file table | 0, 2.8, 4 |
| D-10603 Q-E | `.cargo/config.toml:10` comment only: `cargo vendor --locked --sync crates/tr-libevent-sys/Cargo.toml vendor`; proven once in the S3 worktree (`git status --porcelain vendor/` empty), never in the main checkout | 1.4, 4 S3, 7 |
| D-10603 G1/G2 | the S1/S2 records state why the loop entries and `event_add`/`event_base_loopexit` are `unsafe fn` (raw pointers under a loop-thread contract / caller `timeval`), with the per-file table of sec. 4 measured before and after | 4 |
| counting (D-10603 per-file) | S1 unit tests that contain an `unsafe` block live in `tests/rw31f_ev_loop_unit.rs` (`#[path]` from rw31f_golden.rs, no mod.rs line), so ev_loop.rs's per-file count is production only (+9) | 3.5, 4 S1 |

r3 answers design review 2 (`docs/audit/batches/C100/reviews/design-review-2.md`, G1-G11, ACCEPT WITH CHANGES, and the
F1/F4/F7 parts it calls partly resolved) and applies the OWNER rulings D-10601 (Q-A..Q-D on r2) and D-10602 (S0 goldens,
`evbuffer_round_trip` wording). r2 was 1bee6d8a (worker 100-D2), r1 67e7a3e2 (worker 100-D1). r2 answered design
review 1 (`reviews/design-review-1.md`, F1-F14, REJECT) and D-10600 Q1-Q6. S0 landed as C100-S0 f56272b1 (L1-L10, T1-T9,
two link tests; record `S0-goldens.md`); sec. 3.2 and Appendix A/B give what is still to write.

## r2 -> r3 changes

| finding / ruling | what changed | section |
|---|---|---|
| G1 (major) safe loop entry on a forgeable key | every loop entry is `unsafe fn` (`event_base_loop`, `event_base_dispatch`, `EvLoop::run`) with one loop-thread contract; why a runtime thread binding is not enough (forgeable first run; creator binding breaks unmodified tests that run a base on a spawned looper); the contract is named by the `event_new`/`event_base_once` contract and the daemon `AssertSend` SAFETY; recount | 2.1, 2.5, 2.8, 4 |
| G2 (major) safe fns reading `*const timeval` | `event_add`, `event_base_loopexit` are `unsafe fn` ("`tv` is null or valid for reads"); `event_pending` never reads or writes `tv` (non-null: ignored, debug log); recount (S1 +9, S4a daemon_posix -4) | 2.5, 4 |
| G3 (major) level-trigger only for persistent READ | after an fd's fan-out: re-MOD of the full union when any persistent source on the fd is still armed for any direction, under `state` after checking the fd entry still exists; golden F1e | 2.4, 3.2, App. B |
| G4 (major) pass order, late sources | pseudo-code now has the top-of-pass snapshot drain (entries present at the post-poll critical section, counted in `n`); fan-out bounded by `fan_seq` (a source armed after the post-poll section waits for the next pass); goldens L13, F1f | 2.1, 2.4, 3.2, App. B |
| G5 (major) delete / re-add mid-dispatch | Ev sources carry `active` result bits set at fan-out, cleared by `event_del`/`event_free`, checked before the callback; evcompat one-shots are deleted lazily at their own turn (event.c:1647-1650); `event_add` on an inserted or active event is a no-op (event.c:2647-2648); `event_del` removes a queued `Activation::Event`; `Running::Event(id)` marker for activation-queue callbacks; DEV timer_ev.007 stays IoWatch-only; golden F1g | 2.2, 2.4, 3.2, App. B |
| G6 (major) `FdWatch` is `pub(crate)` | S4a makes `FdWatch` and `FdWatch::new` `pub` (timer_ev.rs:1044-1063, inside the grant 476-1105) with a doc comment on the Drop wait; S4a file list | 2.8, 4 S4a |
| G7 (minor) mutation defects | L12 old-code mutation replaced; T11 own mutation (event.c:2759); T8 gets a new-loop mutation; L5 effect text corrected (hang, killed by the watchdog) | 3.2, App. B |
| G8 (minor) registry | inline `run` only after `REG` is released; `unique_lock` releases `REG` before locking; lock order "session mutex -> REG allowed, REG never held while blocking"; why a stale session address cannot hit a new session | 2.7 |
| G9 (minor) S1 guards | `for_base`: `assert!(key & KEY_BASE == 0)` before the libevent branch; `have_events` = any source (armed or not) | 2.1, 4 S1 |
| G10 (minor) API and loop details | `event_new` with `EV_SIGNAL`/`EV_ET`/`EV_CLOSED` or a `None` callback returns null; contract names the loop thread; non-zero-tv loopexit `got_exit` timing in the ev_loop DEV row; `fire` takes the post-poll `now`; L9 records `on_timer` (link.rs:4-6) with the body | 2.1, 2.2, 2.5, 3.2, 6 |
| G11 (minor) `registered_for_test` | listed in the S1 delta; keeps its per-source meaning | 2.4, 4 S1 |
| D-10601 Q-A | `crates/tr-libevent-sys` stays as a non-member crate in the tools/u10d form; conditions (no libevent symbol in the release daemon, no build of it in a G0 log, one documented command, one passing run in the gate record), final fate DC-04; S3 rewritten | 1.4, 3.4, 3.6, 4 S3 |
| D-10601 Q-B | tr_udp.rs 363-409 `open_udp_socket` is an RS-12 skip; upstream lines it mirrors: tr-udp.cc:170-214 (IPv4) and 216-261 (IPv6) | 1.2, 2.9, 4 S4b, 6 |
| D-10601 Q-C | ranges recorded as granted | 4, 7 |
| D-10601 Q-D | AssertSend form chosen: S4a net -10 against -7 for the C-callback form; create/use/drop on the daemon loop thread only (stated in SAFETY) | 2.8, 4 S4a |
| D-10602 | `evbuffer_round_trip`: "no counterpart (a Vec cannot be null; push cannot fail)" with the C lines quoted; landed S0 layout (`rw31f_link.rs`, adapter `ev`) | 3.2, 3.4 |

Base: `port` 94df0eef (code = C97 d7419826). Stacked target: A98-RW gated head c8a872f2 (contains B99's RW-01 5645e52d
and A98 RW-19b wave 3). Line numbers are port 94df0eef unless marked "A98:" (c8a872f2). Only `session.rs` moves
between the two in the ranges below (A98 offsets: +1 for lines 90..7333, -3/-1/0/+13 around 8116-8150, +74 after
8152); every other file listed is line-identical on both, or B99 changed single lines in place (named where it matters;
review F11 confirmed the offsets). Test files live in `crates/libtransmission/src/tests/` ("tests/" below).

Sources read: as r1 (PLAN-units-rewrites.md RW-31f 312-318; handover/coord-97.md 10-30; C61/RW-31-gonogo.md sec. 4-5;
A88/RW-19-design.md; A98 BUG-94-S10-design.md sec. 8; B94/RS-12-notes.md 15-36; PLAN-units-unsafe.md UNS-02, UNS-19;
D-19029, D-19038, D-19041, D-19045, D-19050, D-19052, D-19054, D-19055, D-9303, D-10017, D-10302, D-10303, D-6931,
D-685, D-695, D-697, D-10600), plus libevent 2.1.12 `upstream/third-party/libevent/event.c`, `evmap.c`,
`test/regress.c`; vendor/mio 1.2.5 (vendor/mio/Cargo.toml:16) `src/sys/unix/waker/eventfd.rs`; scripts/count-unsafe.sh.

## r1 -> r2 changes

| finding / ruling | what changed | section |
|---|---|---|
| F1 (blocker) two events on one fd | per-fd registration in the bridge (one epoll registration per fd, union of interests, newest-first fan-out as evmap); goldens F1a-F1d; grep result; delta to the bridge code stated | 2.4, 3.2, 4 S1 |
| F2 loopexit/once(NULL) | immediate activations appended to the loop's active queue (event.c:2076-2098, 3393); only a non-zero tv uses the heap, through a new `Armed` target variant (`fire` changes at one call site); L5 rewritten, L5b added | 2.2, 2.5, 3.2 |
| F3 S1 scope | S1 = native bridge constructor + native branches + per-fd registration + ev_loop.rs; `for_base` creates libevent bridges only; only `rw31f_loop_cases` gets a native instance in S1; thread cases run natively from S2 | 4 S1 |
| F4 soundness | `event_new` and `event_base_once` are `unsafe fn` with the contract; key-only functions safe; `event_base`/`event` are ZST opaque keys from a counter (never dereferenced); `free_old` keeps its block with a ZST SAFETY note; unsafe recounted | 2.5, 4 |
| F5 SigState | SigGuard keeps owning the state; the watch closure holds a non-owning pointer and the base key (no `LoopHandle`, no cycle); `remove_source` drops removed closures after releasing `state`; general rule "no closure captures a strong handle of its own loop" | 2.8, 2.4, 5 |
| F6 wake protocol | one invariant under the bridge `state` lock (`polling`, `sleep_until`, `wake_pending`), wake after unlock; active queue drained to empty; Poll restore guard; waker token filtered; `fire` only when the earliest deadline is due; stress golden T11 and gate golden L12 | 2.3, 3.2 |
| F7 regress tests, weak goldens | 15 regress.c tests for the API evcompat re-implements migrated (R1-R15, passing on libevent in S0); T8 and T2 strengthened; distinct mutations for L6, L10, T6, T9; new goldens L11 (loopexit before run), T10 (post after exit dropped on the dropping thread, S4c); a new-loop mutation per golden | 3.2, 3.3 |
| F8 / Q3 | per D-10600 Q3: `evbuffer_round_trip` and `evhttp_new_succeeds` migrated (same names and assertions, original body quoted above, against the Rust replacements, passing before S3); `zero_timeout_timer_fires_once` moved to L9 and recorded as a move; no test retired; option K (keep the C tests in a non-member crate) costed for the OWNER | 3.4, 7 Q-A |
| F9 shutdown order | after the join: registry removal, free the work event, then drain; lookups post under the registry lock; miss rules per caller (queue/run: dropped on the caller, debug log; unique_lock: falls back to today's form); loop drop clears queue/timers/sources outside locks | 2.7 |
| F10 inventory | u10d Cargo.lock, root Cargo.toml:14, crates/README.md:54-57, `tr_evthread_init` callers, difftest `unused_unsafe`, lib_regress.rs and difftest-lib in 3.1, session_thread.rs:301 | 1, 3.1, 4 |
| F11 ranges | tr_udp.rs: ctor 344-526, blocks 428-431 / 507-510, `event_callback` 208-327 (205-207 = `//|` + SAFETY); twin helper needs 363-515 | 1.2, 4 S4b |
| F12 deviations | rpc_server.rs:2138 maker row; `Bridge::find` miss = None (no detached bridge) | 2.7, 6 |
| F13 small gaps | no mpsc (work queue stays `Mutex<VecDeque>` in session_thread Shared; activations in the bridge state); mio version from vendor; registry miss on a freed key for the daemon stop path | 2.2, 2.8 |
| F14 / Q1 | RW-19 items 1, 12 and the data part of 3 move to new unit RW-19c (track A); S5 writes its plan entry with the item texts | 2.9, 4 S5 |
| Q2 | the 14 import lines and 2 path-qualified lines are listed changes, bodies byte-identical with diff proof | 3.6 |
| Q4 | one final full G-set over S0-S5 plus the S3-head checkpoint | 4, 5 |
| Q5 | ranges re-listed per stage with "granted" or "new" | 4 |
| Q6 | new module `crates/libtransmission/src/ev_loop.rs` (loop + evcompat) with its lib.rs line and LEDGER row; nothing existing moved; timer_ev.rs and utils_ev.rs keep mirroring upstream and change only call sites, imports and the Rust-only bridge section | 2.0, 4 |
| worker 100-S0 | S0 golden delta (new / changed / unchanged) for the COORD | Appendix A |

## 0. Summary

- The bridge of RW-31b/c (`timer_ev.rs:476-1105`) already owns the mio `Poll`, the timer `BinaryHeap`, the socket
  sources and the "wait for a running callback" rule. libevent only does three things for it today: block on an
  epoll that contains the mio epoll fd (`poll_ev`/`timer_ev`, timer_ev.rs:600-601, 659-660), activate the session
  work event (`event_active`, session_thread.rs:577) and end loops (`event_base_loopexit`, session_thread.rs:514, 530;
  daemon_posix.rs:119). RW-31f gives those three to a Rust loop in the new module `ev_loop.rs` (Q6): it blocks in
  `mio::Poll::poll` with the earliest live heap deadline as timeout, keeps libevent's active queue as a FIFO of
  activations (work, once callbacks, loop exit, `event_active`), and wakes through one `mio::Waker`.
- `event_base` and `event` stay as names: ZST opaque key types in `ev_loop::evcompat`, the libevent subset the
  migrated tests, the daemon and difftest call, re-implemented on the loop with the bindgen signatures (sec. 2.5), so
  the migrated test bodies stay byte-identical (D-697). Six evcompat functions stay `unsafe fn` (two store a C
  callback, two read a caller `timeval`, two enter the loop) and so does `EvLoop::run` (r3, G1/G2).
- Six stages: S0 goldens and migrated libevent tests on the old code; S1 the loop beside libevent (native bridges,
  per-fd registration); S2 the flip; S3 wiring removal (`tr-libevent-sys` leaves the workspace and stays as a
  non-member crate, D-10601 Q-A); S4a-S4d unsafe cuts and homed items; S5 records.
- Net unsafe (scripts/count-unsafe.sh, per file): production about -39 (r4, H7; range -36..-46); tests about +57
  (range +45..+70; S0 landed +15, the rest from the Appendix A/B/C goldens, migrated regress tests and the S1 unit
  tests file).
- RW-19 items 1, 12 and the data part of item 3 go to the new unit RW-19c (D-10600 Q1).

## 1. Inventory: remaining libevent use on 94df0eef, with the replacement of each site

Grep used (comment lines `//|`, `//>` and the vendored C excluded): `tr_libevent_sys|event_base|event_new|event_add|
event_del|event_free|event_active|evthread|evutil_|Bridge::for_base|lock_raw|unlock_raw|RecursiveRawGuard|FdWatch|
IoWatch|EvTimerMaker|evhelpers|getaddrinfo`, and `grep -rn tr_libevent_sys crates/*/src tools/difftest` (36 lines, all
listed below). Names such as `evhttp_read_header`, `evbuffer_readln_crlf`, `evutil_parse_sockaddr_port` in
rpc_http.rs, net.rs, sys_net.rs are the 1:1 Rust ports of D-695 (no FFI) and are not listed. "Stage" = where the site
changes. "C100 file" = on the C100 file list of target/sched/inflight-C.txt; other files need a D-647 range (sec. 4).

### 1.1 Driver core
| file:line | what | replacement | stage |
|---|---|---|---|
| timer_ev.rs:41-66 | `EvTimerMaker { event_base_: *mut event_base }` (1:1 timer-ev.h) | unchanged code; `event_base` is the evcompat key type | S2 (import only) |
| timer_ev.rs:97 | `use tr_libevent_sys::*` | `use crate::ev_loop::evcompat::*` | S2 |
| timer_ev.rs:127 | `EvTimer::new_raw`: `Some(Bridge::for_base(base))` | `Bridge::find(base)` (None on an unknown key: the timer never starts, as for a null base today; debug log) (F12) | S2 |
| timer_ev.rs:499-518 | `ev_ctl`: `event_add`/`event_del_noblock` on the bridge's two libevent events (1 unsafe) | S1: skipped for native bridges; S2: deleted | S1, S2 |
| timer_ev.rs:520-578 | `SourceCb`, `SourceKind {Fd, Io}`, `IoSource` (with `registered`), `Armed { gen, timer, repeat }`, `BridgeState` | S1: `SourceKind::Ev` added (evcompat fd events); `registered` moves to the new per-fd `FdEntry` (sec. 2.4); `Armed.timer` becomes `target: TimerTarget { EvTimer(usize), Event(u64) }`; `BridgeState` gains `fds`, `sched` (ev_loop's `LoopSched`, sec. 2.3) | S1 |
| timer_ev.rs:596-611 | `Bridge { key, registry, poll: Mutex<(Poll, Events)>, poll_ev, timer_ev, state, idle, next_id }` | S1: `poll: Mutex<Option<(Poll, Events)>>` (taken out by a running native loop), `waker: Option<mio::Waker>`, `native: bool`; S2: `poll_ev`/`timer_ev`/`native` deleted | S1, S2 |
| timer_ev.rs:615, 635-672 | `BRIDGES`; `for_base` creates the bridge lazily and `event_new`s `poll_ev`/`timer_ev` (1 unsafe); `lookup` | S1: `for_base` unchanged (returns a registered native bridge by key, creates only libevent bridges); new `Bridge::new_native(key)` and `Bridge::find(key) -> Option`; S2: `for_base` = `find` or panic (only caller left: timer_test.rs:1050, live base) | S1, S2 |
| timer_ev.rs:686-715 | `arm`/`disarm`/`rearm_timer_event` | `rearm_timer_event`: libevent bridge as today; native bridge: the wake rule of sec. 2.3 (same critical section) | S1 (native branch), S2 (libevent branch deleted) |
| timer_ev.rs:718-768 | `fire` (deadline order, 1 ms due_by 721, round boundary 731, persistent `deadline + every` 742, `handleTimer` call 759), `on_timeout` | `fire` keeps its order rules; the call at 759 becomes a `match` on `TimerTarget` (EvTimer: as today; Event: run the ev_loop event's callback with `EV_TIMEOUT`, sec. 2.2); `on_timeout` deleted in S2 | S1, S2 |
| timer_ev.rs:771-818 | `add_source`/`remove_source` (`ev_ctl(poll_ev)` on first/last source; closures dropped under `state` 809-811) | per-fd registration (sec. 2.4); removed closures dropped after `state` is released (F5); `poll_ev_added` kept only as "any source registered" (exit-on-empty) | S1 |
| timer_ev.rs:823-871 | `add_io`, `set_armed`, `sync_io` | `sync_io(fd, token, io)` becomes `sync_fd(fd)` (union of every source on the fd) | S1 |
| timer_ev.rs:889-965 | `on_poll`; `dispatch_ready` (zero-timeout poll 900, NEVENT growth 908-919, epoll-order fan-out, level re-register 961-963) | S1: `dispatch_ready_events(&Events)` split out (fd -> sources fan-out, newest-armed first); the native loop passes its own blocking poll's events; NEVENT growth kept; waker token skipped. S2: `on_poll` deleted | S1, S2 |
| timer_ev.rs:969-1003 | `run_io` | unchanged | - |
| timer_ev.rs:1010-1043 | `free_events` (1 unsafe), `release_base`, `Drop for Bridge` | S2: `free_events` deleted; `release_base` = registry removal (called by evcompat `event_base_free`); Drop keeps only the registry retain | S2 |
| timer_ev.rs:1045-1105 | `FdWatch::new(base,..)`, `IoWatch::new(base,..)` (`for_base` at 1055, 1078); `registered_for_test` 1093-1100 | `Bridge::find` (None on an unknown key); S1: `registered_for_test` reads the fd entry (G11, sec. 2.4); S4a: `FdWatch` and `FdWatch::new` become `pub` (G6) | S1, S2, S4a |
| utils_ev.rs:62, 66, 84-88 | `EvhttpDeleter`, `evhttp_unique_ptr = EvOwned<evhttp>`, `EvFree for evhttp` | `[no-equivalent: no evhttp since RW-31d (rpc_conn.rs HttpServer); utils-ev.h line kept as //|]` (grep: only rpc_server.rs:513 names it, in a `//|` line) | S2 |
| utils_ev.rs:134-139 | `EvOwned::free_old`: `T::free(unsafe { p.as_mut() })` | unchanged code; SAFETY note: `T` is a ZST key type, a `&mut` to a non-null aligned ZST accesses no memory | S2 (note) |
| utils_ev.rs:160 | `use tr_libevent_sys::*` | `use crate::ev_loop::evcompat::*` | S2 |
| utils_ev.rs:175-219 | deleters: `release_base` + `event_base_free`; `event_del` + `event_free`; `evhttp_free` (4 unsafe) | safe evcompat `event_base_free` (does the release) / `event_del` + `event_free`; evhttp deleter `[no-equivalent]` | S2 |
| session_thread.rs:3, 182, 301 | `use tr_libevent_sys::*` (301: inside the evthread section) | 3, 182: `use crate::ev_loop::*`; 301 goes with its section | S2 |
| session_thread.rs:204-399 | evthread lock/cond/id callbacks, `init_evthreads_once` (9 unsafe) | deleted; `//|` lines stay under `[no-equivalent: libevent threading; the Rust loop needs no lock callbacks (RW-31f)]` | S2 |
| session_thread.rs:403-411 | `make_event_base`: `tr_evthread_init` + `event_base_new` (1 unsafe) | `EvLoop::new()` (owner of a native base) | S2 |
| session_thread.rs:418-431 | `tr_evthread_init` (`Once`) | kept as a no-op entry; callers (all unchanged): daemon.rs:803, 1080, 1116, 1166; timer_test.rs:48; port02c_timer_regress.rs:38; tests/rw31c_watchdir.rs:105; rw31c_* and dht_test helpers; tools/difftest/src/bin/difftest-lib.rs:390; tools/difftest/tests/lib_regress.rs:30 | S2 |
| session_thread.rs:459-467 | `work_queue_event_ = event_new(base, -1, 0, on_work_available_static, Arc ptr)` (1 unsafe) | `ev_loop::ActiveEvent::new(&loop, closure)` whose closure holds a `Weak` of Shared and calls `on_work_available` (Rust form of event_new + event_active) | S2 |
| session_thread.rs:510-540 | Drop: `event_base_loopexit` x2 (2 unsafe), BUG-84 unlock (session_thread.013), join, drain (session_thread.012) | `loop.loopexit()` x2 (immediate activation, sec. 2.2), same order, BUG-84 kept; after the join: registry removal (S4c), free the work event, then drain (sec. 2.7) | S2, S4c |
| session_thread.rs:547-551, 774-776 | `event_base()` returns `*mut event_base` | returns the evcompat key | S2 |
| session_thread.rs:568-579 | `queue`: push to `work_queue_` + `event_active(work_queue_event_)` (1 unsafe) | push (unchanged) + `work_queue_event_.activate()` | S2 |
| session_thread.rs:615-674 | `session_thread_func`: `event_base_once(ToggleLooping, NULL tv)`, `event_base_loop(NO_EXIT_ON_EMPTY)`, `event_base_loop(0)` (4 unsafe incl. the extern C ToggleLooping) | `loop.once_now(Box<FnOnce>)` (the NULL-tv once is an immediate activation, event.c:2076-2081, 2096), `loop.run(EVLOOP_NO_EXIT_ON_EMPTY)`, `loop.run(0)`; `libc::signal(SIGPIPE)` (621) stays | S2 |
| session_thread.rs:679-713 | `on_work_available_static` extern C (1 unsafe) + `on_work_available` (steal, then run) | static deleted; `on_work_available` unchanged | S2 |
| session_thread.rs:750-772 | `Shared { work_queue_: Mutex<VecDeque> }`, `work_queue_event_`, `evbase_` | `work_queue_` unchanged; `work_queue_event_: Option<ActiveEvent>`; `evbase_: EvLoop` | S2 |
| shim/conc.rs:68-69, 104-126 | `Mutex::lock_raw/unlock_raw/try_lock_raw` (3 `unsafe fn`; only user: test 721-735) | kept with `raw_lock_unlock_across_calls` (D-10600 Q3; DC-02 candidate); S5 updates PLAN RW-31f "What" text (PLAN-units-rewrites.md:314) | - |
| shim/conc.rs:285-294 | `RecursiveMutex::lock_raw/unlock_raw/try_lock_raw` (only users: session_thread.rs:233, 239, 250) | deleted | S2 |
| shim/conc.rs:248, 328-334 | `RecursiveRawGuard = Guard<Arc<RecursiveMutex>>` | stays (safe since UNS-02; the plan's "raw parts" is stale text) | - |

### 1.2 Users of the base (session thread side)
| file:line | what | replacement | stage |
|---|---|---|---|
| session.rs:1966-1972 (A98:1967-1973) | `tr_session::event_base(&mut self) -> *mut tr_libevent_sys::event_base` | type path (S2); body unchanged | S2 |
| session.rs:1940-1962 (A98:1941-1963) | `queue_session_thread`/`run_in_session_thread`: `(*this).session_thread_.as_deref_mut()` (2 unsafe; R1, item 3, DEV session.052/.053) | `SessionLoops::post(this as usize, f)` / `::run(..)` (registry, sec. 2.7); signatures stay `unsafe fn` | S4c |
| session.rs:2018-2026 (A98:2019-2027) | `unique_lock(this: *const)`: `addr_of!((*this).session_mutex_)` (1 unsafe; DEV session.051) | registry mutex clone first; on a miss today's form (sec. 2.7); unsafe unchanged | S4c |
| session.rs:3799 (A98:3800) | `use tr_libevent_sys::*` | evcompat | S2 |
| session.rs:4524-4590 (A98:4525-4591) | BoundSocket ctor/dtor (driver range); only 4539 (A98:4540) `evbase: *mut tr_libevent_sys::event_base`; 4564 `FdWatch::new` | type path only | S2 |
| session.rs:3744-3745 | `timer_maker_` before `session_thread_` (drop order: the thread drops after the maker) | unchanged | - |
| session.rs:8339 (A98:8413), 8361 | `EvTimerMaker::new(session_thread...event_base())`, stored as `timer_maker_` | unchanged | - |
| session.rs:8354-8420 (A98:8428-8494) | `this_ptr = Box::into_raw(..)` | one statement after 8420 (A98:8494): `SessionLoops::register(this_ptr as usize, session_thread.poster(), session_mutex_.clone())` | S4c |
| session.rs:6866-6870 (A98:6867-6871) | `tr_sessionClose`: `(*session).am_in_session_thread()` (1 unsafe) | optional registry form | S4c (optional) |
| rpc_conn.rs:29 | `use tr_libevent_sys::*` (HttpServer `base`, FdWatch/IoWatch/EvTimerMaker on it) | evcompat import; the base IS the loop now | S2 |
| rpc_server.rs:636-650 | `debug_assert_session_thread`: `(*session).session_thread_.as_deref()` (1 unsafe) | registry `in_loop_thread` | S4c |
| rpc_server.rs:2136-2140 | `(*self.session).timerMaker().create__2(..)` (1 unsafe) | `EvTimerMaker::new(SessionLoops::base(session)).create__2(..)` (deviation row, sec. 6) | S4c |
| rpc_server.rs:2244-2248 | `(*self.session).event_base()` (1 unsafe) | registry lookup | S4c |
| rpc_server.rs:578, 580, 703, 711, 2353 | `SessionWeak` Send/Sync, sessionId/settings read, `unique_lock` | stay (session data, RW-17 / RW-19c) | - |
| peer_io.rs:36 | `use tr_libevent_sys::*` (EV_READ/EV_WRITE) | evcompat | S2 |
| peer_io.rs:1151-1166 | `(*self.session_).event_base()` (1 unsafe) + `IoWatch::new` | registry lookup (-1) | S4c |
| tr_udp.rs:30 | `use tr_libevent_sys::*` (EV_READ) | evcompat | S2 |
| tr_udp.rs:63-68 | `watch_udp_socket`: `FdWatch::new((*session).event_base(), ..)` (1 unsafe) | registry lookup; closure calls `on_readable(session, fd)` | S4b (closure), S4c (lookup) |
| tr_udp.rs:69-78 | `event_add_or_close` (BUG-43b, DEV tr_udp.116) | unchanged semantics | S4b |
| tr_udp.rs:205-327 | `//|` + SAFETY 205-207; `unsafe extern "C" fn event_callback(s, type, vsession)` at 208 | `unsafe fn on_readable(session: *mut tr_session, s)` with the RS-12 `match` (no extern C, no `c_void`); the `TR_ASSERT(type == EV_READ)` line becomes `[no-equivalent]` | S4b |
| tr_udp.rs:344-526 | `tr_udp_core::new` (v4 block 363-436, v6 block 440-515; watch lines 428-431, 507-510) | watch lines only; the RS-12 `open_udp_socket(family)` twin is not done: RS-12 skip "kept: merging the twin departs from upstream's structure" (D-10601 Q-B; the two blocks mirror upstream tr-udp.cc:170-214 and 216-261, which are themselves two inline copies, so the duplication is upstream's, not the port's) | S4b |
| tr_udp.rs:703-704, 730-736 | tests `sys_event_add(&event_unique_ptr::default())`, `bug43b_event_add_failure_closes_and_resets_the_socket` | unmodified | - |
| tr_lpd.rs:20-21, 190 | `use tr_libevent_sys::*`, `evutil_socket_t` | evcompat (`evutil_socket_t` from shim::sys) | S2 |
| tr_lpd.rs:896-902 | `FdWatch::new(event_base, sock, closure { unsafe { event_callback::<p>(fd, EV_READ, this) } })` | closure calls `(*this).onCanRead(p)` (RS-12) | S4b |
| tr_lpd.rs:957-972 | `pub unsafe extern "C" fn event_callback<const ip_protocol>` | deleted; `//|` lines under `[deviation]` | S4b |
| watchdir_inotify.rs:43 | `use tr_libevent_sys::event_base` | evcompat | S2 |
| sys_net.rs:8, 40-49 | `use tr_libevent_sys::*`; `#[cfg(test)] sys_event_add(&event_unique_ptr)` (1 unsafe) | evcompat; `event_add` stays `unsafe fn` (G2), the block stays | S2 |
| net.rs:1401, announcer_http.rs:36 | unused `use tr_libevent_sys::*` | removed | S2 |
| announcer_udp.rs:1808 (B99 rewrote it in place), tr_dht.rs:1400-1470 | inline `getaddrinfo` | `sys_net::sys_getaddrinfo` (D-10303 follow-up) | S4d |

### 1.3 Daemon (UNS-19 rest homes, PLAN RW-31f Status line 316)
| file:line | what | replacement | stage |
|---|---|---|---|
| daemon.rs:16 | `use tr_libevent_sys::*` | `use libtransmission::ev_loop::evcompat::*` | S2 |
| daemon.rs:105-131 | `EventBase { base }`: `event_base_new` 114, `event_base_dispatch` 122, `event_base_free` 129 (3 unsafe) | S2: names; S4a: the new/free blocks go (safe evcompat); the dispatch block stays (loop entry is `unsafe fn`, G1; r4 SAFETY in the H1 form: `EventBase` is `!Send` and its key is not published, so only the creating thread runs it; every callback on the daemon base (watch-dir timer, inotify watch, signal watch, status timer) is registered by `start()`/`run()` on that thread and may run there; `dispatch` is a safe private fn, discharge in sec. 2.1 "Safe wrappers") | S2, S4a |
| daemon.rs:133-144 | `TimerEvent` Drop: `event_del` + `event_free` (1 unsafe) | S4a: production status tick = `EvTimerMaker` repeating timer; `TimerEvent` kept for the in-crate tests | S4a |
| daemon.rs:167-193 | `StopHandle { requested, waker }` (DEV daemon.257, .259) | unchanged (Fix A stays, coord-97:20); comment 646 reworded in S4a; 1105 sits in the unmodified test module and stays (S5 records it as stale text) | S4a |
| daemon.rs:633-643 | `unsafe extern "C" fn periodic_update_cb(.., arg)` | S4a: body moves to safe `status_tick(rt)`; production closure and the test-support extern C both call it | S4a |
| daemon.rs:800-806 | `tr_evthread_init(); EventBase::new()` (DEV daemon.258) | no-op init from S2; DEV daemon.258 withdrawn | S2 |
| daemon.rs:884-929 | `run()`: watch-dir `EvTimerMaker::new(base)` 896, `event_new(base, -1, EV_PERSIST, periodic_update_cb, self)` 910, `event_add(1 s)` 919, dispatch 925 | S2 names; S4a repeating timer + `loop.run(0)` | S2, S4a |
| daemon.rs:1027-1189 | in-crate tests (`event_base_once` with a zero tv at 1089, 1130; `SigGuard::new(base.base, ..)` 1037, 1085, 1121, 1181) | unmodified; the zero-tv once is an immediate activation on both builds (F2) | - |
| daemon_posix.rs:5-8, 18 | header text; `use tr_libevent_sys::*` | S4a reworded; S2 evcompat | S2, S4a |
| daemon_posix.rs:81-87 | `SigState { signals, events, poll, base, rt }` | `base` stays as a key (Copy, used for the safe loopexit) | - |
| daemon_posix.rs:91-121 | `poll_fd_cb` extern C (decl, `&mut *arg`, `&*state.rt`) + `event_base_loopexit(state.base)` 119 | S4a: a `FdWatch` closure (sec. 2.8); the loopexit block stays (`unsafe fn`, G2; null tv) | S4a |
| daemon_posix.rs:125-148 | `SigGuard { ev, state: NonNull }` Drop: `event_del`/`event_free` 134-137, `Box::from_raw` 146 | S4a: `SigGuard { watch: Option<FdWatch>, state: NonNull }`; Drop: watch first, then the state, outside any bridge lock | S4a |
| daemon_posix.rs:179-193 | `SigGuard::new(base, ..)`: `as_ref` 182, `event_new` 184, `event_add` 189 | signature kept for the tests; body registers the watch | S4a |

### 1.4 Tools, build wiring, vendor, scripts, docs
| file:line | what | replacement | stage |
|---|---|---|---|
| tools/difftest/src/lib_dht.rs:18, 121, 165, 183, 188 | import; `*mut tr_libevent_sys::event_base`; `event_base_new`, `event_base_loop(ONCE|NONBLOCK)`, `event_base_free` in `unsafe` blocks | evcompat; the new/free blocks around now-safe calls are removed (tools/difftest has no `unused_unsafe` allow; clippy `-D warnings`); the loop block stays (`unsafe fn`, G1; SAFETY: created and run on this thread in `run`) | S2 |
| tools/difftest/Cargo.toml:12, crates/libtransmission/Cargo.toml:25, crates/daemon/Cargo.toml:15 | `tr-libevent-sys` dep | removed | S3 |
| Cargo.toml:4, 14 | `members = ["crates/*", ..]`; `cmake = "0.1"` in `[workspace.dependencies]` (only user tr-libevent-sys) | 4: `exclude = ["crates/tr-libevent-sys"]` added (line after 4); 14: removed, the crate names `cmake = "0.1"` itself (D-10601 Q-A, Q-C: C100 Cargo wiring) | S3 |
| Cargo.lock:143, 153, 251, 550-556; vendor/cmake | lock entries; `cmake` only for tr-libevent-sys | root lock regenerated (entries of tr-libevent-sys and cmake gone); vendor/cmake kept for the non-member crate: the vendor recipe becomes `cargo vendor --locked -s crates/tr-libevent-sys/Cargo.toml vendor` (diff of vendor/ = none) | S3 |
| .cargo/config.toml:10 (comment) | "regenerate with `cargo vendor --locked vendor`" | r4 (D-10603 Q-E, comment only, no config key change): "regenerate with `cargo vendor --locked --sync crates/tr-libevent-sys/Cargo.toml vendor` (the `--sync` keeps the crates of the non-member tr-libevent-sys, e.g. cmake)"; proven once in the S3 worktree (sec. 4 S3) | S3 |
| tools/u10d/Cargo.lock:139, 315 | its own workspace; names `tr-libevent-sys` through libtransmission | regenerated in S3 (diff = libevent removal only, D-10601 Q-C) | S3 |
| crates/tr-libevent-sys/ (Cargo.toml, build.rs, src/lib.rs, tests/link.rs) | the crate (CMake build at build.rs:104) | stays as a non-member crate in the tools/u10d form (D-10601 Q-A): Cargo.toml gets `[workspace]` and literal `edition = "2021"`, `license-file = "../../COPYING"`, `publish = false`, `bindgen = "0.72"`, `cmake = "0.1"` (no `.workspace = true`, a non-member cannot inherit); own Cargo.lock (generated offline from vendor/); build.rs, src, tests/link.rs byte-identical; final fate DC-04 | S3 |
| crates/README.md:54-57 | the tr-libevent-sys section | reworded: "non-member crate (not built by the workspace, ci.sh or the image); tests: `scripts/dev.sh cargo test --manifest-path crates/tr-libevent-sys/Cargo.toml`" (D-10601 Q-C) | S3 |
| scripts/miri.sh:26, 42; scripts/asan-leaks.py:27 | libevent archive `ls`; sys-crate list | entries removed | S3 |
| tools/difftest/cpp/build*.sh, driver_lib.cc; tools/depgraph/depgraph.py | C++ reference links upstream libevent; doc tool | unchanged (upstream/third-party/libevent stays for the reference oracle, so the r1 dockerignore item is dropped) | - |

### 1.5 Tests that use libevent names (bodies unchanged; sec. 3.6 lists the changed lines)
`use tr_libevent_sys..` at: timer_test.rs:16, port02c_timer_regress.rs:25, port02c_ev_adapter.rs:5, test_fixtures.rs:33,
watchdir_test.rs:37, dht_test.rs:57, announcer_udp_test.rs:52, handshake_test.rs:45, rw31c_bridge_io.rs:12,
rw31c_listener.rs:17, rw31c_peer_io.rs:23, rs03_peer_wire_golden.rs:19, rw31d_conn_core.rs:20, bug83_regress.rs:14.
Path-qualified in a body: watchdir_test.rs:220 (`*const tr_libevent_sys::timeval`), lpd_test.rs:217 (return type).
Non-comment libevent names used in test bodies (grep, all inside the evcompat subset): `event_base_new/free/loop/
dispatch/loopexit`, `event_new/add/del/free`, `EV_READ/WRITE/PERSIST`, `EVLOOP_ONCE/NONBLOCK`, `evutil_socket_t`
(port02c_timer_regress.rs, test_fixtures.rs:240, timer_test.rs:50, 1050, watchdir_test.rs:119-244, dht_test.rs:923,
934, announcer_udp_test.rs:312, rw31c_bridge_io.rs:35, rw31c_listener.rs:99, rs03/rw31c_peer_io EV_ names,
handshake_test `evutil_socket_t`), plus crates/tr-libevent-sys/tests/link.rs (3 tests).

Two event sources on one fd (F1 grep over src/tests, crates/daemon, tools/difftest for `FdWatch::new`, `IoWatch::new`,
`watch_read(`, `event_new(` with an fd): only `test_combined` (port02c_timer_regress.rs:833-880: `combined_reader`
FdWatch on p0 and on p1, plus a raw `EV_WRITE` event on each). Distinct fds: `test_persistent` (writer p0, reader p1),
`test_simpleclose_rw` (a1 / b1), rw31c_bridge_io.rs:229-249 (udp / ours). Production: one source per fd (tr_udp,
tr_lpd, watchdir, rpc_conn listener and connections, peer_io, BoundSocket, daemon SigGuard).

## 2. Target design

### 2.0 Module layout (Q6)
- New `crates/libtransmission/src/ev_loop.rs` (Rust-only, our design under D-697; C lines quoted as plain comments,
  as timer_ev.rs:617-621 does, not a `//@ upstream:` section): `LoopSched` (scheduling state, stored in the bridge
  state, sec. 2.3), `EvLoop` (owner of a native base), `run(flags)`, the active queue, `ActiveEvent`, the session
  loop registry is NOT here (it is session-thread state, session_thread.rs, sec. 2.7), and `pub mod evcompat`
  (sec. 2.5) with its unit tests. One lib.rs block (`pub mod ev_loop;`, between `pub mod error;` at lib.rs:139 and
  `pub mod file_capacity;` at :144, same attribute lines as its neighbours) and one LEDGER row
  (`RW-31f ev_loop.rs,unit,"crates/libtransmission/src/ev_loop.rs",...`, form of LEDGER.csv:243 rpc_conn.rs).
  gen_mods.py does not reproduce lib.rs (coord-97:26); the line is added by hand, as for rpc_conn.rs (lib.rs:301).
- timer_ev.rs keeps the 1:1 timer-ev.cc part and the Rust-only bridge section (476-1105); only that section, the
  import (97) and the bridge lookup in `new_raw` (127) change. utils_ev.rs keeps its 1:1 form; only its import, the
  deleter bodies and the evhttp lines change. Nothing existing moves to ev_loop.rs.

### 2.1 The loop (`ev_loop::run`)
- Ownership: `EvLoop` (owner; `Drop` = `event_base_free`) holds `Arc<Bridge>` of a native bridge
  (`Bridge::new_native(key)`). A native bridge's `poll` is `Mutex<Option<(Poll, Events)>>`; `run()` takes the Poll
  out for the whole run and puts it back through a drop guard (`PollGuard`) that also clears `running_loop` and
  `loop_thread`, on return and on unwinding from a panicking callback (F6). No lock is held across `epoll_wait`.
- `running_loop` (in `LoopSched`) makes a second concurrent or re-entrant `run` return -1 (event.c:1934-1939,
  regress.c:1812 `test_bad_reentrant`, migrated as R10).
- Loop entry is `unsafe` (r3, G1). `EvLoop::run`, evcompat `event_base_loop` and `event_base_dispatch` are `unsafe fn`
  with one contract, "the loop-thread contract" (r4 wording, H1 (a): what the caller can check): *every callback
  registered on this base may be run on the calling thread (what it captures may be used there), and no other thread
  runs the base at the same time.* (The second half is also enforced at run time: a concurrent `run` returns -1,
  `running_loop`.) The loop thread of a base is the thread whose `unsafe` caller of the loop entry vouches for this, as
  it is today (every loop entry is an `unsafe` libevent call now). The caller vouches for the callbacks it can see;
  callbacks registered by safe code elsewhere are the residual RES-1 below, not part of what it can check. Why not a
  runtime binding instead
  (review 2 G1, first option): keys are forgeable (`without_provenance_mut`), so a binding to the thread of the first
  run can be taken by safe code that runs a forged key first, and the callbacks then run there; a binding to the
  creating thread is not forgeable but breaks unmodified tests that create a base on the test thread and run it on a
  spawned looper (rw31c_bridge_io.rs:35/49, rw31c_listener.rs:99/114, port02c_timer_regress.rs:1171-1174), and the
  session base is created by the constructor's caller and run on the session thread. r4 (H1 (d)): the unsafe entry
  keeps the caller's part of the obligation (the callbacks it registered or knows, and exclusive running) in unsafe
  code (D-685) with no test change; it does not cover callbacks registered by safe code it never sees (RES-1).
  `EvLoop::run` is `unsafe` too: `EvLoop` is a `pub` type and a safe `run` would let safe code run a loop on a thread
  where a `Timer` callback made on another thread (`!Send`, timer.rs:95) then runs. Callers: session_thread.rs (2
  blocks, SAFETY of sec. 2.6, r4 H1 (b) form), daemon.rs:122, lib_dht.rs:183, the tests' existing blocks.
- Residual RES-1 (r4, H1 (c); pre-existing, identical with libevent today, not widened by RW-31f): `Timer` callbacks
  are `Box<dyn FnMut()>` without `Send` (timer.rs:95), and `EvTimerMaker::new(base)` (timer_ev.rs:42), `create` and
  `EvTimer::set_callback` (timer_ev.rs:222) are safe and callable on any thread; so safe code anywhere can register a
  callback with thread-bound captures that the loop thread then runs, and no loop-entry caller can vouch for it.
  (`FdWatch::new`/`IoWatch::new` take `Box<dyn FnMut(i32) + Send>`, timer_ev.rs:1051, 1074: no gap there.) S2 narrows
  nothing here but closes the forged-key branch (`Bridge::find` miss instead of libevent `event_new` on a fake
  pointer). Candidate fixes, both outside RW-31f because they change the timer.h mirror (`Timer::set_callback`
  signature, timer.rs:95) or its `start` semantics: a `Send` bound on `set_callback`, or a creation-thread check in
  `EvTimer::start`. Record: a DEV ev_loop row or a PLAN UNS item; home: per OWNER (COORD asks), sec. 7 Q-F. S5 writes
  it where the OWNER rules.
- Safe wrappers that enter the loop (r4, H5, D-685), each with its discharge:
  | wrapper | where | becomes `unsafe`? | discharge |
  |---|---|---|---|
  | `EventBase::dispatch` | daemon.rs:120-123 (private, safe) | no | `EventBase` is `!Send` (raw pointer field) and its key is never published, so only the creating thread can call it; every caller is on the creating thread: `start()`/`run()` on main (daemon.rs:804, 925) and the in-crate tests' dispatcher threads, which create base, guard and dispatch on one thread (daemon.rs:1083-1092, 1119-1136, 1179-1183; verified); every callback on that base is registered on that thread. The block's SAFETY (daemon.rs:122) states this; S4a's drop review checks it |
  | `session_thread_func` | session_thread.rs:615 (private, safe, takes `*mut event_base`) | no | its only caller is the spawn in the constructor (session_thread.rs:475), which passes the session's own base on the thread it spawns; nothing else runs that base (S2 keeps the two loop blocks in it with the sec. 2.6 SAFETY) |
  | `waitFor__3` | tests/test_fixtures.rs:220-241 (`pub fn`, any `*mut event_base`) | no (test file, byte-identical rule) | test-only; its callers create the base on the calling thread or hand it to one looper; its SAFETY note ("`evb` is a live event_base") understates the new contract: recorded in the S2 record as stale SAFETY text (unmodified test rule) |
  | `run_loop` | tests/port02c_timer_regress.rs:56-59 | no (unmodified file) | as `waitFor__3`: test-only, stale SAFETY text recorded in the S2 record |
  | watchdir fixture `event_base_dispatch` | tests/watchdir_test.rs:223 (inside a fixture method) | no (unmodified file) | as above; stale SAFETY text recorded |
  | rw31f `run(base, flags)` | tests/rw31f_loop_cases.rs:126 (S0 f56272b1, new in this unit) | no (test-private helper) | new file of this unit: the S0b worker rewords its SAFETY note to the loop-thread contract (every case creates, runs and frees its base on the test thread or names the one looper) |
  | lib_dht `run` loop | tools/difftest/src/lib_dht.rs:183 | no (the loop block stays `unsafe`) | base created, run and freed in the same function on one thread; SAFETY reworded in S2 to the contract |
  | `SigGuard::new` | daemon_posix.rs:179 (`pub(crate)`, takes a raw base key) | no | not a loop entry, but S4a's `SendPtr` argument needs the key to be an `EventBase` made on the calling thread: runtime check (sec. 2.8) |
- `run(flags) -> i32` transcribes event.c:1923-2025 (C lines as plain comments); r3 writes the whole pass (G4):
  ```
  lock state: running_loop? -> -1; running_loop = true; loop_thread = me; got_term = false; unlock   // event.c:1934-1954
  loop {
    lock state:
      if got_term { break }                                                                     // 1960-1963
      timeout = if active queue non-empty || NONBLOCK { 0 } else { earliest live deadline - now (None = infinite) }   // 1967-1979
      if !NO_EXIT_ON_EMPTY && !have_events && active queue empty { ret = 1; break }            // 1981-1986
      polling = true; sleep_until = earliest live deadline (None when timeout is 0 or infinite) // sec. 2.3
    unlock
    poll.poll(events, timeout)        (EINTR = no events; other error: ret = -1, break)         // 1992-1998
    lock state:                                                                                 // post-poll section
      polling = false; wake_pending = false; now = Instant::now()
      due = earliest live deadline <= now; batch_end = st.seq; fan_seq = st.seq
      pre = active.len()                                   (snapshot: the pre-poll activations)
    unlock
    n = run_active(pre)      (pops exactly `pre` entries from the front, one by one; activations they make are
                              appended behind and are not part of the snapshot)                // head of activequeue
    n += dispatch_ready_events(events, fan_seq)   (fd sources, sec. 2.4; waker token skipped;
                              only (source, direction) armed at seq <= fan_seq)               // evsel->dispatch activations
    if due { n += fire(batch_end, now) }   (due timers, deadline then arming order; `now` of the post-poll section)  // 2001-2003
    n += run_active(until empty)   (everything appended in this pass, FIFO, incl. entries appended while draining) // 2005-2006, 1643
    if ONCE && active queue empty && n != 0 { break }                                          // 2007-2010
    if n == 0 && NONBLOCK { break }                                                             // 2011-2012
  }
  ```
  `run_active` skips an `Activation::Event` whose event lost its active bits (sec. 2.2) without counting it. A pre-poll
  `Exit` in the snapshot sets `got_term`; the rest of the pass (fd, timers, drain) still runs, then the loop breaks at the
  top, as event.c:1736 checks only `event_break` inside the queue and 1960 checks `gotterm` at the top.
  `have_events` = a live armed timer, or any source on the bridge (registered or not, armed or not: an `IoWatch` with
  nothing armed keeps the loop alive today, timer_ev.rs:825-830; T5 and the session's second `run(0)` depend on it,
  G9), or any pending evcompat event (event_haveevents).
- Rule for sources added mid-pass (G4): a callback of this pass that arms a source (a new FdWatch/IoWatch/Ev source, a
  re-armed one-shot direction, an `event_add` after an `event_del`) gets an arm sequence > `fan_seq`, so the fan-out of
  this pass skips it even when its fd is in this batch (libevent: it was not active when the queue was built; today's
  bridge: its own token is not in the batch, timer_ev.rs:925-927); it runs in the next pass (the MOD made at arming
  re-evaluates readiness). A timer armed in this pass waits for the next pass (`batch_end`, below). An activation made
  in this pass runs in this pass (the final drain), as in libevent.
- Pass order. libevent: activations made before the poll are at the head of the active queue; the poll activates fd
  events (evmap order); `timeout_process` activates due timers; `event_process_active_single_queue` then runs the
  queue until it is empty, appending activations made by callbacks at the tail (event.c:3393). The new loop, as the
  pseudo-code: [pre-poll activations (snapshot)] [fd callbacks] [timer callbacks] [activations made in this pass,
  until empty]. Golden L13 pins the first part (G4).
- Timer batch boundary: `batch_end` is taken BEFORE the fd callbacks, so a timer armed by an fd callback waits for the
  next pass, as a libevent timer added after `timeout_process` (event.c:2003). Today's bridge takes it at the start of
  `fire` (timer_ev.rs:722), and a re-arm from an fd callback removes the already-active bridge timer event from the
  active queue (event.c:2692-2704), pushing the whole due batch to the next pass. The new loop runs the batch that was
  due before the pass; this is upstream's behaviour (one libevent event per timer) and gets a DEV timer_ev row (sec. 6).
- `fire` time (G10): `fire` takes the `now` of the post-poll section as an argument (one call-site change; the
  libevent path's `on_timeout` passes `Instant::now()` until S2 deletes it), so a timer that becomes due during long fd
  callbacks fires in the next pass, as libevent's `timeout_process`, which uses the time cached right after the
  poll and before any callback of the pass runs (event.c:1990 clear, 1992 dispatch, 2001 `update_time_cache`, 2003
  `timeout_process`; our post-poll `now` is that read). Its 1 ms `due_by` is `now + 1 ms` of that `now`.
- Fire gate (F6): `fire` runs only when the earliest live deadline is at or before `now` after the poll (no slack); its
  own 1 ms `due_by` (timer_ev.rs:721) then applies inside that batch as today. mio rounds the timeout up to whole ms
  (vendor/mio/src/sys/unix/selector/epoll.rs:47-58), so a timeout wake is never early; a socket or work wake before a
  deadline never runs the timer early. Golden L12.

### 2.2 Active queue, once, loopexit, event_active (F2)
- `LoopSched.active: VecDeque<Activation>`, `enum Activation { Event(u64) /* ev_loop event id, res bits in the event */,
  Once(Box<dyn FnOnce(i16) + Send>) /* event_base_once with NULL/zero tv, res = EV_TIMEOUT */, Exit /* loopexit(NULL) */ }`.
- `event_base_once(base, fd, what, cb, arg, tv)` (event.c:2051-2109): `-1` when the base is unknown, when `what` has
  `EV_SIGNAL|EV_PERSIST`, or has no event bits (regress.c:2811 `r < 0`); `what & (EV_TIMEOUT|EV_READ|EV_WRITE) ==
  EV_TIMEOUT` with a NULL or zero tv: `Activation::Once` appended (event.c:2076-2081, 2096); with a non-zero tv: a heap
  timer whose target is a one-shot ev_loop event (`TimerTarget::Event`), freed after its callback; an fd once: a
  one-shot `SourceKind::Ev` source freed after its callback. Pending once events are freed by `event_base_free`
  (libevent `once_events` list).
- `event_base_loopexit(base, tv)` = `event_base_once(base, -1, EV_TIMEOUT, loopexit_cb, base, tv)` (event.c:1844-1847):
  NULL or zero tv appends `Activation::Exit` (sets `got_term` when it runs; the drain goes on to empty, then the loop
  breaks at the top, event.c:1960); a non-zero tv arms a heap timer whose callback appends `Exit`.
  Consequence (L5, L5b): callbacks already active and those appended after the exit callback still run in that pass;
  no fd is dispatched and no timer fires after an in-callback `loopexit(NULL)`. Today's daemon and session code rely
  on nothing else.
  Non-zero tv (G10): the timer callback appends `Exit`, so `event_base_got_exit` turns true when the queue reaches it,
  later in the same pass; libevent sets `event_gotterm` in the timer's callback itself. No caller reads `got_exit`
  during a pass (R2 reads it after the loop returned), so the difference is not observable; it is written in the
  ev_loop DEV row (sec. 6).
- `event_active(ev, res, ncalls)`: if the event is not active, mark it active with `res` and append
  `Activation::Event(id)`; if it is, `res` is OR'ed in (event.c:2939-2942). A same-thread call never wakes; a
  cross-thread call follows sec. 2.3.
- Delete during dispatch (G5): every evcompat event has `active: i16` (result bits; non-zero = EVLIST_ACTIVE).
  `event_del`/`event_free` clear it and remove the event's `Activation::Event(id)` from the queue (a `retain` under
  `state`; event_del -> `event_queue_remove_active`), and, for an Ev fd source, take it out of the current fan-out
  (sec. 2.4). `run_active` and the fan-out check `active != 0` at the event's turn, take `res = active`, clear it, and
  only then call. `event_add` on an event that is inserted (armed) or active is a no-op for its fd part (event.c:
  2647-2648); with a tv it re-arms the timeout as libevent does.
- Running marker (G5): a callback run from the active queue sets `running = Some((Running::Event(id), thread))`
  (new variant beside `Timer` and `Source`); `event_del`/`event_free` from another thread wait for it through the
  existing `wait_not_running` (timer_ev.rs:692-700), as libevent's autoblocking `event_del` (event.c:2789,
  2892-2893); a same-thread call (from the callback itself) does not wait. L10 pins the cross-thread wait.
- One critical section per turn (r4, H6), for every callback the loop runs (Ev fan-out entry, `Activation::Event`,
  `Activation::Once`, `TimerTarget::Event` in `fire`): in ONE `state` critical section the loop (1) checks that the
  source/event still exists and, for an evcompat event, that `active != 0`, (2) takes `res` and clears `active` (and
  for a one-shot deletes it, sec. 2.4), (3) sets `running = Some((Running::Source(token) | Running::Event(id),
  thread))`, (4) takes the callback to call: a clone of its `SourceCb` `Arc` (as timer_ev.rs:520, 1000-1002 do today)
  for an Ev source or event, the moved-out `Box<dyn FnOnce>` for `Activation::Once`. It then releases `state` and calls
  the clone. A cross-thread `event_free(ev)` therefore either runs before (1) (the turn is skipped) or after (3) (it
  waits in `wait_not_running` until the callback returned); it can never return between the check and the call. An
  `event_free` of the event inside its own callback (same thread, no wait) drops only the registry's reference; the
  closure lives in the clone until the call returns. Today's code does the same in one section (`run_io`
  timer_ev.rs:971-980, `fire` 752-753). After the call one section clears `running` and notifies `idle`.
- `fire` change (timer_ev.rs:759): `match target { EvTimer(p) => unsafe { EvTimer::handleTimer(p) } (as today),
  Event(id) => run the event's callback with EV_TIMEOUT through ev_loop }`; deadline order, `batch_end`, persistent
  `deadline + every` (742) and the `running` marker (753) are unchanged, so a cross-thread `event_del` waits for a
  running evcompat timer callback through the existing `disarm` wait (timer_ev.rs:692-700).

### 2.3 Wake protocol (F6)
State (all in `LoopSched`, a field of `BridgeState`, so it is guarded by the one bridge `state` mutex):
`polling: bool`, `sleep_until: Option<Instant>`, `wake_pending: bool`, `active`, `got_term`, `running_loop`,
`loop_thread`. The Waker is `Bridge.waker` (token `usize::MAX`; source tokens are `st.seq` values, never that).

Invariant W: the loop reads the active queue and the heap top, and writes `polling = true` and `sleep_until`, in one
`state` critical section immediately before `poll`; every producer (`arm`, `event_active`, `once`, `loopexit`, work
`activate`, source registration of a one-shot direction) changes the queue or heap and decides to wake in its own
`state` critical section: `if polling && !wake_pending && (activation || deadline < sleep_until.unwrap_or(MAX))
{ wake_pending = true; sleep_until = min(sleep_until, deadline) }`, and calls `waker.wake()` after unlocking.
Why no wake-up is lost: a producer either runs before the loop's critical section (the loop then sees its change and
computes timeout 0 or the earlier deadline) or after it (it sees `polling == true` and wakes). mio's Waker on Linux is
an eventfd registered READABLE (vendor/mio/src/sys/unix/waker/eventfd.rs `new`, `wake` writes 1 and resets on
`WouldBlock`); a write between the loop's unlock and `epoll_wait` leaves the eventfd ready, so that `epoll_wait`
returns at once. The loop never reads the eventfd (edge-triggered: each write is a new edge); the waker token is
skipped in `dispatch_ready_events`. Orderings: all four fields are read and written under the mutex, so no atomics are
involved. Same-thread producers never wake: `polling` is false while the loop runs callbacks.
`loop_thread` is `Some(id)` only while `run` executes (cleared by the guard); `am_in_loop_thread` is false otherwise.
Source registration needs no wake (epoll sees a registration made during `epoll_wait`).
Pinned by: T6 (one earlier arm), T9 (200 cross-thread posts), T11 (10 000 cross-thread arms, each earlier than the
current sleep, each must fire within 50 ms x k), L6 (cross-thread loopexit), and the S1 mutations "wake skipped",
"`sleep_until` written outside the critical section" and "`wake_pending` never cleared" (sec. 3.2).

### 2.4 Per-fd registration (F1)
libevent keeps any number of events per fd (evmap: one `evmap_io` per fd, events inserted at the head,
evmap.c:346, activated in list order, evmap.c:434). The bridge today registers each source's fd with its own token,
so a second source on a registered fd gets EEXIST from `sync_io`/`add_source` (timer_ev.rs:780, 861-871) and never
fires. New bridge structure (S1, timer_ev.rs Rust-only section):
- `fds: HashMap<i32, FdEntry { token: usize /* own, never reused (st.seq) */, registered: Option<Interest>,
  sources: Vec<(usize /*source token*/)> }>` and `fd_by_token: HashMap<usize, i32>`. Sources keep their tokens and
  kinds (`Fd`, `Io`, new `Ev`). `IoSource.registered` moves to `FdEntry.registered`.
- Interest of an fd = union of: every `Fd` source (READ), the armed directions of every `Io` source, the armed
  interest of every `Ev` source. `sync_fd(fd)` (replaces `sync_io`): ADD when not registered and the union is
  non-empty, MOD when it changed or a one-shot direction was re-armed (re-evaluates readiness, as today), DEL when
  empty. epoll_ctl never blocks; called under `state`.
- Fan-out (`dispatch_ready_events(events, fan_seq)`), per ready fd with (r, w) (the epoll.c:489-492 mapping kept):
  1. Collect, under `state`, every (source, direction) that is armed for a ready direction AND whose arm sequence is
     <= `fan_seq` (G4: sources armed after the post-poll section wait for the next pass, sec. 2.1). Order newest-armed
     first (arm sequence; a persistent source's position is its add time, as libevent does not re-insert a persistent
     event). For each collected Ev source set `active |= bits` (EVLIST_ACTIVE, G5).
  2. Io sources (IoWatch): disarm their fired one-shot directions and `sync_fd` BEFORE any callback, as today
     (timer_ev.rs:930-944; DEV timer_ev.007 stays, IoWatch only). Ev sources are NOT disarmed here (G5, below).
  3. Run the collected entries one by one with no lock held, `running = Source(token)`. Before each: re-check under
     `state` that the source still exists and, for an Ev source, that `active != 0` (an earlier callback may have
     `event_del`'ed or freed it: it is skipped, as libevent's `event_del` takes it off the active queue); take `res`,
     clear `active`; a one-shot Ev source is deleted now, at its own turn (disarm + `sync_fd`), before its callback
     (event.c:1647-1650 `event_del_nolock_` of a non-persistent event in `event_process_active_single_queue`).
     r4 (H6): the check, the `res` take, the one-shot deletion, the `running` marker and the callback clone are one
     critical section (sec. 2.2 "One critical section per turn").
  4. Level re-arm (G3; r4, H2): once for EVERY ready fd entry of the batch, after that fd's fan-out, whether or not a
     callback of the fd ran (an fd whose collected sources were all skipped, or that had nothing collected because
     every source on it was re-armed after `fan_seq`, still gets this step), under `state`: if the fd entry still exists (looked up by
     fd AND its own token, so a fd that a callback removed, closed and another thread re-registered under a new token
     is not touched) and any persistent source on it (Fd, persistent Ev of either direction) is still armed for any
     direction, `sync_fd` with a MOD of the full union (READ and/or WRITE). libevent's epoll backend is
     level-triggered in both directions without `EV_ET`, so an `EV_WRITE|EV_PERSIST` event fires on every pass while
     the socket is writable (port02c `test_persistent`, port02c_timer_regress.rs:697-705, `multiple_write_cb`
     609-648) and an `EV_READ|EV_PERSIST` event on every pass while data is left; the MOD re-evaluates readiness and
     queues the fd again. Today's re-register (timer_ev.rs:959-963) runs under the `running` marker; the entry check
     under `state` replaces that guard. epoll_wait re-checks readiness of queued items, so a MOD made while the fd was
     still ready does not produce a stale report after the data was read.
     Why for every ready fd (H2): mio registers edge-triggered and the poll consumed the fd's edge. Two persistent
     READ events A, A2 on fd X, and a pre-poll activation C that does `event_del(A); event_add(A)` and the same for A2:
     the union stays READ, so `sync_fd` makes no epoll call at the re-add; both get arm sequences > `fan_seq` and are
     skipped this pass; no callback of X runs. With the step only "after the last callback" X would keep its unread
     data and never be reported again (lost wakeup); libevent's level-triggered epoll reports X on the next pass. The
     step for every ready fd makes the MOD, so X is queued again and A, A2 run in the next pass. Golden F1h.
- Same-fd re-add (G5): lazy deletion gives libevent's result for one-shot siblings. A (newer) and B one-shot READ on one
  readable fd: both active; A runs and calls `event_add(B)`: B is still inserted and active, so it is a no-op
  (event.c:2647-2648); B runs and is deleted at its turn; after the pass B is not pending (regress.c:2141-2160
  `re_add_read_cb` pattern, same-fd variant). With eager disarm B would stay pending. Golden F1g. The union keeps B's
  READ until B's turn, so no extra epoll call is made between A and B.
- `remove_source(token)`: removes the source from its fd entry, `sync_fd` (DEL only when the union becomes empty;
  the entry goes with its last source), waits for a running callback as today, and drops the removed closures AFTER
  `state` is released (F5; changes the RW-31c r4 rule written at timer_ev.rs:809-810, reviewed in S1).
- `for_base` guard (G9): in S1 `for_base` begins with `assert!(base as usize & KEY_BASE == 0, ..)` before the libevent
  branch, so a native key whose bridge is gone (Weak dead) panics instead of calling libevent `event_new` on a fake
  pointer (timer_ev.rs:659-660). Unit test in S1.
- Test hook (G11): `IoWatch::registered_for_test` (timer_ev.rs:1093-1100) keeps its meaning "what epoll holds for this
  source": `None` when the source's fd entry is not registered, else `(READ, WRITE)` = the source's own armed
  directions that the entry's registered interest contains. Its users (rw31c_bridge_io.rs:105-109, rpc_conn.rs:346)
  have one source per fd, so the union equals the source's interest and they pass unmodified.
- Delta to "byte-identical": `add_source`, `remove_source`, `add_io`, `set_armed`, `sync_io`, `dispatch_ready`,
  `registered_for_test`, `for_base` (the assert) change; `run_io`, `fire` (apart from its call site and `now`
  argument), `wait_not_running`, `RunGuard`, `FdWatch`/`IoWatch` APIs do not (S4a then makes `FdWatch` `pub`, sec.
  2.8). With one source per fd the epoll calls are the ones made today (same ADD/MOD/DEL sequence; the level re-arm
  MOD replaces today's re-register of a persistent READ source), so every existing bridge test is a regression test of
  the change.
- Goldens (sec. 3.2): F1a FdWatch read + an `EV_WRITE` event on one fd, both fire; F1b two `EV_READ` events on one
  fd, both run, newest first; F1c `event_del` of one keeps the other firing; F1d dropping the FdWatch keeps an
  `EV_READ` event on the same fd firing and vice versa; r3: F1e persistent `EV_WRITE` fires on consecutive passes (G3),
  F1f a source added mid-pass on a fd of the batch waits for the next pass (G4), F1g same-fd one-shot re-add (G5);
  r4: F1e split into F1e-W and F1e-R (H4), F1h a ready fd whose sources are all re-armed in the pass is reported
  again in the next pass (H2).
  Migrated: R7 `test_multiple_events_for_same_fd` (regress.c:2345), R8 `test_simpleread_multiple` (341). Existing:
  `test_combined` and `test_persistent` unmodified.

### 2.5 `evcompat` (`ev_loop::evcompat`; production-visible: daemon and difftest use it) (F4)
- Types: `#[repr(C)] pub struct event_base { _p: [u8; 0], _m: PhantomData<(*mut u8, PhantomPinned)> }` and `event` the
  same (ZST, `!Send`, `!Sync`, `!Unpin`, like bindgen opaque types); `timeval = libc::timeval`; `event_callback_fn =
  Option<unsafe extern "C" fn(evutil_socket_t, c_short, *mut c_void)>`; constants `EV_TIMEOUT/EV_READ/EV_WRITE/
  EV_SIGNAL/EV_PERSIST/EV_ET` and `EVLOOP_ONCE/NONBLOCK/NO_EXIT_ON_EMPTY` as `u32` (the bindgen types, so `as i16`/
  `as c_short`/`as i32` casts in tests compile unchanged; the S1 worker copies the exact signatures from the generated
  `out/bindings.rs`).
- Keys: `event_base_new`/`event_new` return `std::ptr::without_provenance_mut(KEY_BASE | id)` (Rust 1.84+, toolchain
  1.91.1) with `id` from a process-wide counter (never reused) and `KEY_BASE = 1 << 62` (not a user-space address on
  Linux x86-64/aarch64, so in S1 a native key never equals a libevent base address). A key is never dereferenced;
  a process-wide registry maps it to the bridge (bases: `BRIDGES`; events: `EV_KEYS: Mutex<HashMap<usize,
  (Weak<Bridge>, u64)>>`, no lock held while taking a bridge `state`). Forming `&mut event_base`/`&mut event` from a key
  (the 1:1 deleters, utils_ev.rs:175-209, and `free_old` 134-139) is sound: the type is zero-sized, so the reference
  covers no bytes and only needs a non-null aligned pointer. A stale key (after free) is a registry miss.
- `unsafe fn`, store a C callback: `event_new(base, fd, what, cb, arg) -> *mut event` and `event_base_once(base, fd,
  what, cb, arg, tv) -> c_int`. Contract: `cb` may be called with `fd`, the result bits and `arg` on the base's loop
  thread (the thread(s) admitted by the loop-thread contract of sec. 2.1), any number of times until `event_free(ev)`
  returns (once: until it ran or the base was freed); `arg` must be valid for that and may be used on that thread
  (G10); `tv` (once) is null or valid for reads. Inside, the callback is wrapped in a Rust closure capturing `(cb, arg
  as usize)` (both `Send`), whose body is the only place that calls it: `// SAFETY: contract of event_new` +
  `unsafe { cb(fd, res, arg as *mut c_void) }`. No `unsafe impl Send`.
  `event_new` returns null (and logs at debug) when `what` has `EV_SIGNAL`, `EV_ET` or `EV_CLOSED`, or `cb` is `None`
  (G10; libevent accepts these but the subset has no backend for them; grep: no caller outside `//|` lines); the
  constants stay exported so casts in tests compile.
- `unsafe fn`, read a caller `timeval` (G2): `event_add(ev, tv)` and `event_base_loopexit(base, tv)`. Contract: `tv`
  is null or valid for reads of one `timeval` for the duration of the call. The one read in each carries a SAFETY
  comment (lib.rs:26 allows `unsafe_op_in_unsafe_fn`, so it is not a block of its own). `event_add`: timer events:
  `tv` arms the heap, NULL does nothing (event.c:2620ff); fd events: NULL arms the directions (a no-op when the event is
  inserted or active, event.c:2647-2648, sec. 2.2), non-NULL `tv` returns -1 (read/write timeouts are not in the
  subset, no caller). `event_base_loopexit` = once with `loopexit_cb` (sec. 2.2).
- `unsafe fn`, enter the loop (G1): `event_base_loop(base, flags)`, `event_base_dispatch(base)` (= `run`), with the
  loop-thread contract of sec. 2.1.
- Safe (keys only, no pointer read; a miss returns -1 or does nothing): `event_base_new`, `event_base_free` (registry
  removal, then the base's events, once events, active queue and sources are taken out under the lock and dropped after
  it, F9), `event_base_got_exit`, `event_base_got_break` (always 0: `event_base_loopbreak` is not provided), `event_del`
  (waits for the event's running callback on another thread, as libevent's autoblocking event_del, event.c:2789,
  2892-2893, sec. 2.2), `event_free` (del + forget), `event_active(ev, res, ncalls)`, `event_pending(ev, what, tv)`:
  returns the pending and active bits (event.c:2375ff) and never reads or writes `tv` (G2): a non-null `tv` is ignored
  with a debug log (libevent would write the timeout into it, event.c:2397-2402; no caller passes one).
- Not provided: `event_assign` (needs caller storage of `struct event`), `event_base_loopbreak`, priorities,
  `event_active_later_`, fd timeouts, signals, evbuffer, evhttp, evutil C functions (no caller; handshake_test only
  names them in `//|` lines). Regress tests that need them are listed as out in sec. 3.3.
- Unsafe (r3): +8 in evcompat (6 `unsafe fn` declarations: `event_new`, `event_base_once`, `event_add`,
  `event_base_loopexit`, `event_base_loop`, `event_base_dispatch`; 2 callback blocks) and +1 for `EvLoop::run` = +9
  in ev_loop.rs. Safe functions keep the tests' and the daemon's `unsafe {}` blocks compiling (`unused_unsafe` allowed:
  libtransmission lib.rs:14, daemon lib.rs:13); difftest's new/free blocks are removed, its loop block stays (sec.
  1.4).

### 2.6 Session thread (session_thread.rs)
Same shape and order as upstream: the constructor makes the loop and the work event, spawns the thread; the thread
calls `once_now(toggle_looping)` (an immediate activation, as upstream's `event_base_once(.., NULL tv)`), runs
`run(EVLOOP_NO_EXIT_ON_EMPTY)`, then `run(0)`, then `toggle_looping`. `queue` = push to `work_queue_` (unchanged,
session_thread.012) + `work_queue_event_.activate()` (coalesced while active, event.c:2939-2942: as libevent, a
post during `on_work_available` re-activates at the tail). `run` = inline on the loop thread, else `queue`. The work
event's closure holds a `Weak` of Shared and the `once_now` closure an `Arc` clone that is dropped when it runs (first
activation of the thread), so `Arc::get_mut` at session_thread.rs:537 still holds once the work event is freed
(sec. 2.7). All `//|` lines stay; the libevent lines get `[deviation: session_thread.0NN]` or `[no-equivalent: ..]`
markers. Unsafe 21 -> 4 (`libc::signal` at 621, the test's AssertSend at 836, and the two `unsafe { loop.run(..) }`
blocks of `session_thread_func`, G1). r4 SAFETY of the two blocks (H1 (b); r3's "made for it" was false: `now_timer_`,
`queue_timer_`, `save_timer_` are created by `tr_session::new_with_rpc_func` on the constructor's thread,
session.rs:8446-8450): "this is the session thread, spawned by this object for this base only; no other thread runs the
base (`session_thread_func` is private and called once, session_thread.rs:475). Every callback on the session base may
run here: the session timers capture only `this: *mut tr_session`, which they use under tr_session's own
session-thread contract; the work event holds a `Weak` of Shared; watch closures are `Send` (`FdWatch`/`IoWatch`
bound); no callback carries thread-bound state (`Rc`, a borrow of a thread-local). Callbacks registered by safe code
elsewhere: RES-1 (sec. 2.1)." The S2 worker greps the `create__2`/`create`/`set_callback` closures registered on the
session base (session.rs, rpc_server.rs, peer_mgr.rs, torrent.rs, announcer*.rs, tr_dht.rs, port_forwarding*.rs and
the rest found by the grep) and lists in the S2 record any capture that is not a raw pointer, a `Weak`/`Arc` of `Send`
data or a `Copy` value; a hit is reported to the COORD before the note is written.

### 2.7 Session loop registry and shutdown order (R1, item 3; F9, F12)
- `SessionLoops` (session_thread.rs, Rust-only section): `static REG: Mutex<Vec<(usize /*session addr*/,
  SessionPoster)>>`, `SessionPoster { shared: Arc<Shared>, work: ActiveEventHandle, base: usize, loop_thread:
  ThreadId, mutex: Arc<RecursiveMutex> }`. Registered right after `Box::into_raw` (session.rs:8420, A98:8494), before
  anything can queue. A lookup never hands a clone out: `post(addr, f)` pushes to `shared.work_queue_` and activates
  the work event WHILE holding `REG` (both non-blocking: a VecDeque push and the sec. 2.3 producer step), so no post
  can be in flight once the entry is gone. Lock order: `REG` -> `work_queue_` mutex -> bridge `state`; nothing takes
  `REG` while holding either of the others. Session mutex -> `REG` is allowed (a holder of `session_mutex_` may call
  `queue_session_thread`); `REG` is never held while blocking and never held while taking the session mutex (G8).
- `SessionLoops::run(addr, f)` (G8): under `REG` it only decides: on a miss, or off the loop thread, it posts as
  `post` does; on the loop thread it takes nothing out but the decision, releases `REG`, and only then runs `f` inline
  (std `Mutex` is not re-entrant: an `f` that calls `queue_session_thread` takes `REG` again). The entry cannot go
  away while `f` runs inline: removal happens after the join of this very thread (below).
- `unique_lock(this)` (G8): clones the `Arc<RecursiveMutex>` under `REG`, releases `REG`, then locks the clone.
- Key = session address (G8): a stale caller holding the address of a freed session cannot reach a new session that
  reuses the address, because every thread that can call with a session pointer off the session thread is joined
  before the free: the curl thread is joined by `Drop for tr_web` (web.rs:801-809), which runs while the session's
  fields are dropped (`web_`, at the latest by `tr_sessionClose`'s `drop(Box::from_raw(session))`, session.rs:6893),
  before the Box memory is released; the session thread is joined in `tr_session_thread_impl::drop` (also a field drop) before
  the registry removal. The entry is therefore removed, and every thread that could hold the address is gone, before
  the address can be reused; a later session at the same address registers fresh. The S4c
  worker greps for other threads holding a `*mut tr_session` past `tr_sessionClose` and lists the result; if one is
  found, the key gets a generation (`(addr, gen)`, `gen` from a counter stored in the session) instead.
- `tr_session_thread_impl::drop` (session_thread.rs:500-541), new order: `is_shutting_down_`; `loopexit`; Deadline
  wait; unlock (BUG-84); second `loopexit`; join; **remove the registry entry (by `Arc::ptr_eq` of Shared)**; **free
  the work event** (its closure holds a Weak of Shared); drop the local Arc; `get_mut` + drain (session_thread.012,
  unchanged text): leftovers are dropped on the dropping thread, never run, as libevent never runs an event of a loop
  that has ended.
- Miss rules (`addr` not registered: before registration, or after the session thread was dropped):
  - `queue_session_thread`, `run_in_session_thread`: the closure is not run; it is dropped on the caller after `REG`
    is released, with a `tr_logAddDebug` line. Callers that can miss: the curl thread (web.rs, after BUG-94 S10)
    racing `tr_sessionClose`; today such a call reaches `session_thread_.as_deref_mut().unwrap()` on a session whose
    thread object is gone (panic or use after free). Session-thread callers cannot miss (the entry outlives the loop).
  - `unique_lock(this)`: the registry clone of `session_mutex_` when registered; on a miss today's
    `addr_of!((*this).session_mutex_)` form (session.rs:2023), which the caller's contract (live session) keeps sound;
    a miss happens only during `tr_session` construction or drop, on the constructing or dropping thread, where no
    other reference to the session is live. The 45 callers (log.rs 4, peer_io.rs 3, peer_mgr.rs 16, rpc_server.rs 1,
    rpcimpl.rs 1, session.rs 8, torrent.rs 12) are therefore all covered by one rule; the S4c worker logs every miss
    in the test run and lists them in the record. Unsafe of `unique_lock`: unchanged (r1 booked -1; withdrawn).
  - rpc_server / peer_io / tr_udp base lookups: miss = None (no watch, no timer), the null-base path they already have.
  - `Bridge::find(key)` on an unknown or freed key: None; `EvTimer::new_raw` then never starts (as a null base),
    `FdWatch::new`/`IoWatch::new` return None. No detached bridge is created (F12).
- `event_base_free` / `EvLoop` drop: registry removal, then the active queue, the once events, the evcompat events,
  the internal timers and the sources are moved out under `state` and dropped after it (libevent frees once events in
  `event_base_free`). Closures registered on a loop hold no strong `Arc<Bridge>` of that loop (rule, sec. 5), so no
  cycle keeps a loop alive past its owner.

### 2.8 Daemon main loop (S2 evcompat, S4a native) (F5, F13)
S2: daemon.rs and daemon_posix.rs change only their import lines; `EventBase` wraps an evcompat base (a native loop),
so the watch-dir timer, the inotify watch (daemon.rs:896-897) and the signal Poll fd event run on the Rust loop.
S4a: `run()` arms a repeating 1 s `EvTimerMaker` timer whose closure calls `status_tick(rt)` (= periodic_update +
"if requested then request()", daemon.rs:636-642) and runs `EventBase::dispatch` (its `unsafe` block stays, G1).
Signals (Q-D: AssertSend form, chosen by the D-10601 test below):
- Visibility (G6): S4a makes `pub(crate) struct FdWatch` and `pub(crate) fn FdWatch::new` `pub` (timer_ev.rs:1044-1063,
  inside the grant 476-1105; `timer_ev` is already `pub mod`, lib.rs:357; fields stay private) with a doc comment:
  "Dropping the watch removes the source; when another thread runs its callback at that moment, the drop waits for it
  to return (never when called from the callback itself). The closure is dropped after the bridge lock is released,
  on the dropping thread." The daemon names it `libtransmission::timer_ev::FdWatch`.
- `SigGuard { watch: Option<FdWatch>, state: NonNull<SigState> }`: the state stays where `Box::leak` put it
  (daemon_posix.rs:174-175) and is owned by the guard; the poll fd is read from the Box before the leak (no `as_ref`).
  The watch closure holds `SendPtr(NonNull<SigState>)` (one `unsafe impl Send`, +1) and the base key (`usize`, Copy).
  It never holds a `LoopHandle`/`Arc<Bridge>`: the stop is `event_base_loopexit(base_key, NULL)`, a registry lookup
  (its block stays: `unsafe fn`, G2; SAFETY: null tv).
- `SendPtr` SAFETY (D-10601 Q-D, G1): "created in `SigGuard::new`, used only by the watch closure, dropped only with
  the closure; all three on the daemon loop thread: `SigGuard` and `EventBase` are `!Send` (raw pointers), so each
  stays on the thread that made it, and `SigGuard::new` (crate-private) accepts only the key of an `EventBase`
  made on the same thread (r4, H5: checked at run time, below; callers: `start()` on main, daemon.rs:808; the in-crate
  tests at daemon.rs:1037 (base and guard on the test thread, no dispatch) and the dispatcher threads, daemon.rs:1085,
  1121, 1181, which create base, guard and dispatch on one thread); the
  closure runs only inside that thread's `EventBase::dispatch` (loop-thread contract, sec. 2.1); it is dropped in
  `remove_source` called by `SigGuard::drop` on that thread, after the bridge lock is released, or with the base's
  sources in `event_base_free` from `EventBase::drop`, also on that thread; no other thread holds the `FdWatch` or the
  base." The cross-thread drop review of S4a checks exactly these three points.
- `SigGuard::new` key check (r4, H5; runtime check chosen over an invariant note): daemon.rs gets a thread-local
  `THREAD_BASES: RefCell<Vec<usize>>` (Rust-only, in the `EventBase` block 105-131, granted); `EventBase::new` pushes
  its key, `Drop for EventBase` removes it; `SigGuard::new` (daemon_posix.rs:179, granted 77-199) returns
  `Err(libc::EINVAL)` before anything is created when `base as usize` is not in this thread's set (no signature change;
  the callers already handle `Err(code)`). So a `SendPtr` can only be made for a base that this thread created and,
  `EventBase` being `!Send`, is the only one that can dispatch or free it. Unsafe: 0. Callers all pass (each creates the
  base on the calling thread, above). Unit test (S4a): a new `#[cfg(test)] mod rw31f_sigguard_tests` appended after
  daemon_posix.rs:312 (`SigGuard` is `pub(crate)`, so crates/daemon/tests cannot reach it; the existing test modules
  error_tests 268-286 and sigfd_tests 288-312 stay byte-identical): a key from another thread's `EventBase` gives
  `Err(EINVAL)`, a key of a dropped `EventBase` gives `Err(EINVAL)`, the own key gives `Ok`. NEW range: daemon_posix.rs
  append after 312 (sec. 7 Q-G); if not granted, the check ships without its own test and the S4a record shows it by a
  scratch run.
- Q-D count (D-10601: AssertSend only if S4a's net unsafe is lower than with the C-callback form). daemon_posix.rs has
  14 today. AssertSend form: `poll_fd_cb` decl, `&mut *arg`, `event_del`/`event_free` block, `as_ref`, `event_new`,
  `event_add` go (-6); `unsafe impl Send for SendPtr` and the state deref in the closure come in (+2); the loopexit
  block, `&*state.rt` and `Box::from_raw` stay: 14 -> 10 (-4). C-callback form (S2 form kept): only the
  `event_del`/`event_free` block can go (both safe now); `event_new`, `event_add` (G2) and loopexit stay `unsafe`
  calls: 14 -> 13 (-1). daemon.rs is the same in both (r4, H7 (a): -5, 23 -> 18; the `#[cfg(test)]` extern C decl
  kept for the unmodified test at daemon.rs:1124 stays in daemon.rs's per-file count). S4a net: AssertSend -9,
  C-callback -6. AssertSend is lower by 3 and the create/use/drop condition holds (above): chosen; the S4a record
  restates both counts as measured.
- `SigGuard::drop` (main, after `run` returned): `self.watch = None` first (remove_source; the closure is dropped
  after the bridge lock is released, sec. 2.4), then `Box::from_raw(state)` outside any bridge lock, as today
  (daemon_posix.rs:146). The `SigState` drop, which may wait in signal-hook's registry half-lock (daemon_posix.rs:
  139-144), therefore never runs under a bridge lock.

DEV daemon.257 loopexit race gone by construction (D-19029 (6)), unchanged reasoning from r1 plus F13:
1. No thread but main can end the daemon loop: `StopHandle` (daemon.rs:173-176) holds an `AtomicBool` and the signal
   Poll's `Waker`, no base key and no pointer.
2. The exit is `loopexit` on main inside the main loop's own watch callback; the loop owner is a local of `start()`,
   dropped by main after `run` returned.
3. A late `StopHandle::request` writes the signal Poll's eventfd, which lives as long as the `DaemonRt` Box.
4. Even a cross-thread `event_base_loopexit(key)` on a freed key would be a registry miss (returns -1), so from S2 on
   the call is harmless, not only unreachable.
Fix A (D-19041) unchanged.

### 2.9 Homed items and how each is resolved
| item | resolution | stage | unsafe |
|---|---|---|---|
| R1 (D-19054 (d)): `&mut (*session).session_thread_` retag on the curl thread (session.rs:1946, 1960) | `SessionLoops::post/run` (sec. 2.7): the curl thread touches no session memory | S4c | -2 |
| RW-19 item 3, run/queue/lock part (D-19038 R3; DEV session.051/.052/.053) | run/queue as R1; `unique_lock` registry-first with the sound fallback (sec. 2.7) | S4c | 0 (lock) |
| RW-19 items 1, 12 and the data part of 3 (`fetch` .100, `set_global_address` .101) | moved to new unit RW-19c, track A (D-10600 Q1); S5 writes its PLAN-units-rewrites.md entry with the item texts and the registry as its prerequisite | S5 (record) | - |
| UNS-19 rest homes (D-9303) | S2 names, S4a removal; `tr_session*` unsafe fns, `SessionRef::as_ref`, `on_rpc_callback` stay with RW-17 | S2, S4a | about -12 |
| UNS-02 "keep lock_raw family unsafe until RW-31f" | RecursiveMutex raw API deleted; Mutex raw API kept with its test (D-10600 Q3) | S2 | shim (not counted) |
| D-6931 SESSION-B13 lock callbacks / BUG-15a rest | evthread callbacks deleted | S2 | in session_thread -19 |
| RS-12 driver spots (D-10017, B94 notes 23-24) | tr_udp `on_readable` with the `match`; tr_lpd `onCanRead` closure; `open_udp_socket(family)` (tr_udp.rs 363-409): RS-12 skip "kept: merging the twin departs from upstream's structure" (D-10601 Q-B); it mirrors upstream tr-udp.cc:170-214 (IPv4 block) and 216-261 (IPv6 block), two inline copies in upstream itself, so the duplication is not port-only; S5 records the skip in the RS-12 status line | S4b | -2 |
| coord-97: rpc_server.rs "where the base goes" | 644, 2138, 2246 via the registry (-3); 578, 580, 703, 711, 2353 stay | S4c | -3 |
| coord-97 / D-10303: getaddrinfo at announcer_udp.rs:1808, tr_dht.rs:1425 | `sys_getaddrinfo` with bytes name and protocol hint (sys_net.rs:1796) | S4d | -7 |
| coord-97: rpc_conn.rs bridge base (29, 260, 283) | plain loop after S2; import only | S2 | 0 |
| coord-97:20 stale comments daemon.rs:646, 1105 | 646 reworded in S4a; 1105 is in the unmodified test module: left, recorded in S5 | S4a | 0 |

### 2.10 Order of effects
Equal to libevent's in every pass (sec. 2.1): pre-poll activations (snapshot), sockets (per fd newest-armed first,
only sources armed before the post-poll section; across fds epoll report order, DEV timer_ev.008), timers due at the
post-poll `now` in (deadline, arming) order, then activations made in the pass until none is left; persistent fd
events of either direction fire on every pass while ready (level re-arm); evcompat one-shots are deleted at their own
turn; timers and fd sources armed in a callback wait for the next pass; an in-callback `loopexit(NULL)`
completes the queue and ends the loop with no further dispatch. Differences from today's bridge: (1) the due batch is
fixed before the fd callbacks (sec. 2.1, DEV row); (2) loopexit/once(NULL) are activations (today they are libevent's
own, so no difference in behaviour); (3) no cached loop time (DEV timer_ev.005 reworded).

### 2.11 What RW-31f does not do
RW-19c items (sec. 2.9); renaming `RecursiveRawGuard`; making the `unsafe fn` callers of queue/run/unique_lock safe.

## 3. Test-first plan (D-697, D-698 (1))

### 3.1 Existing tests that pin the old driver (pass unmodified at every stage)
- timer_test.rs 29 (14 upstream TEST_F, 16 RW31_* goldens incl. `Bridge::for_base`/`queued_for_test` at 1050).
- port02c_timer_regress.rs 19 (incl. `test_combined` 833-880, the F1 case) and port02c_ev_adapter.rs.
- rw31c_bridge_io.rs 5, rw31c_listener.rs 5, rw31c_peer_io.rs 12, rw31c_watchdir.rs 5, rs03_peer_wire_golden.rs.
- rw31d_conn_core.rs 16, rw31d_conn_extra, rw31d_evhttp_conn, rw31d_close_flush, rw31d_web_listener, rw31d_rpc_http,
  bug83_regress.rs 4, watchdir_test.rs, lpd_test.rs 4, dht_test.rs 17, announcer_udp_test.rs 17, handshake_test.rs 17.
- session_thread.rs:802-868 `p6_session_thread_tests` 3 + the 2 doctests at 85-101; cache_session_thread_test.rs
  (A98, 13); bug15a, bug72, bug80, bug80b, rw18, c30, torrent_magnet tests that queue/run on the session thread.
- utils_ev.rs doctests (compile_fail and ok, utils_ev.rs:95 and the ok doctest after it); shim/conc.rs `raw_lock_unlock_across_calls`
  (721-735); b67_sh_golden.rs:1086-1114.
- Daemon: daemon.rs:1027-1189 (4 in-crate tests), crates/daemon/tests rw31e_daemon.rs 6, uns19_daemon.rs 2,
  rw25_daemon.rs 7, bug89_daemon.rs 1, bug50b_writers.
- tools/difftest/tests/lib_regress.rs 6 and the difftest-lib bin (both drive a base through lib_dht.rs) (F10).
- crates/tr-libevent-sys/tests/link.rs 3 (migrated, sec. 3.4; the originals stay byte-identical in the non-member
  crate and run by its one command, D-10601 Q-A).
- Measurements: C69 timer lateness (base p50 -0.22 / p90 1.85 / p99 8.98 / max 77.3 ms) and the C77 pulse interval.

### 3.2 S0 goldens (written and passing on the old code first; delta to r1 marked)
Two cases files included by adapter modules (the port02c pattern): `tests/rw31f_golden.rs` holds `mod lev` (S0:
`use tr_libevent_sys::*`) and, from S1, `mod native` (evcompat), each `#[path]`-including the cases file and an adapter
that provides `watch_read(base, fd, cb)` and `timer_maker(base)` (native adapter: the key is cast to the type the
bridge APIs take; the bridge keys by address only). Bounds scale with `test_deadline_scale()` (k; 2026-11-22, HK-41 part b: k is calibrated once per test binary, 1 unless the worst overshoot of 20 sleeps of 10 ms reaches 50 ms, at most 4; T8's bounds do not scale, see the HK-41 paragraph after the T table).
Each golden names a mutation of the old code (vendored libevent C or our Rust, applied in a scratch worktree only)
that kills it, and a mutation of the new loop for S1 (`N:`), both run once by the S0/S1 worker and recorded.
As landed (S0 f56272b1, S0-goldens.md): the adapter module is `ev` in tests/rw31f_golden.rs (`pub(crate) use
tr_libevent_sys::*`), the link tests are in tests/rw31f_link.rs, and tests/mod.rs 449-450 hold `pub mod rw31f_golden;`
and `pub mod rw31f_link;`; every case runs under `watchdog(name, limit, case)`, so a hang fails its test. The r2 text
below that says `mod lev`/`rw31f_migrated.rs mod link` means these. The "r2 / r3" column marks what r3 adds or
changes (review 2); rows without an r3 mark are as in r2 (Appendix A). Rows marked **r4** are new or changed by
review 3 (Appendix C): F1e-R, F1h (S0b: write on the old code with their old-code mutations) and F1e-W, F1g (N column
only, S1).

`tests/rw31f_loop_cases.rs` (libevent-subset API; base made after `tr_evthread_init`, timer_test.rs:47-50):
| id | r2 / r3 | golden | old-code mutation | new-loop mutation (S1) |
|---|---|---|---|---|
| L1 | unchanged | `event_base_loop(base, EVLOOP_NONBLOCK)` on an empty base returns 1; with one far timer pending returns 0 | event.c:1984 `retval = 1` -> `0` | N: run returns 0 on empty |
| L2 | unchanged | `ONCE|NONBLOCK` runs every active callback and the ones they activate, then returns 0 | event.c:2007-2009 and 2011 exits removed (watchdog) | N: ONCE exit ignores the queue |
| L3 | unchanged | `event_active` e1, e2, e3 run in that order; e2 activates e4, which runs in the same pass after e3 | event.c:3393 `TAILQ_INSERT_TAIL` -> `HEAD` | N: active queue `push_front` |
| L4 | unchanged | readable persistent fd event and an expired timer at one dispatch: fd callback first | event.c:2003 `timeout_process` moved above 1992 | N: `fire` before `dispatch_ready_events` |
| L5 | changed; r3: mutation effect corrected (G7) | in fd callback A (fd event B also ready; C made active before the loop ran): A calls `loopexit(NULL)` then `event_active(D)`; B, C and D all run in that pass, D after the exit callback; the loop returns 0; an fd event E made readable inside A is not dispatched (0 calls) | event.c:2076-2081 `activate` branch removed: `event_add_nolock_(ev, NULL)` of the pure-timeout exit event inserts nothing, so the exit never fires and the loop does not return; L5 fails by its watchdog (10 s x k), not by "one more pass" as r2 said | N: exit armed as a 0 ms heap timer (one more pass serves E) |
| L5b | new | `loopexit(NULL)` inside a timer callback: the other due timers of that batch and the activations it made run; no fd made readable in that callback is dispatched; returns 0 | event.c:1960-1963 gotterm check moved after `evsel->dispatch` | N: drain stops at the exit activation (break mid-queue) |
| L6 | changed (mutation) | `loopexit(NULL)` from another thread ends a `NO_EXIT_ON_EMPTY` loop blocked with no events within 1 s x k | event.c:3030-3031 notify in `event_callback_activate_nolock_` removed | N: cross-thread activation skips `waker.wake()` |
| L7 | changed | `event_base_once(EV_TIMEOUT, tv NULL)` and with a zero tv each run exactly once, in the first pass, with `what == EV_TIMEOUT` | event.c:2096 `EV_TIMEOUT` -> `EV_READ` | N: once(NULL) armed as a 0 ms heap timer (runs one pass late) |
| L8 | unchanged | `event_base_loop(base, 0)` returns 1 at once when empty, and only after the last one-shot timer fired | event.c:1981 condition negated | N: NO_EXIT_ON_EMPTY negated |
| L9 | unchanged (move); r3: `on_timer` named (G10) | link.rs `zero_timeout_timer_fires_once` body byte-identical (moved from crates/tr-libevent-sys/tests/link.rs:25-52 together with its callback `on_timer`, link.rs:4-6; both ranges recorded as a move; the original stays in the non-member crate) | event.c:3181 `timeout_process` returns at entry | N: `fire` skipped for `TimerTarget::Event` |
| L10 | changed (mutation) | `event_del` from another thread while the event's callback runs returns only after the callback returned | event.c:2789 `EVENT_DEL_AUTOBLOCK` -> `EVENT_DEL_NOBLOCK` | N: evcompat `event_del` skips `wait_not_running` |
| L11 | new | `loopexit(NULL)` before `event_base_loop(base, NO_EXIT_ON_EMPTY)` (one far timer pending) is honoured: the loop returns 0 after one pass, within 1 s x k; an `event_active` made before the loopexit runs first | event.c:2061 (after the null-base check) `if (!base->running_loop) return 0;` inserted (once events dropped while no loop runs) | N: `run` clears the active queue at entry |
| L12 | new; r3: old-code mutation replaced (G7) | a 50 ms timer and a socket made readable at 25 ms: the socket callback runs at about 25 ms, the timer not before 50 - 1 ms after its arming | timer_ev.rs `on_poll` (889-893) also calls `self.fire()` after `dispatch_ready`, and `fire`'s `due_by` (721) becomes `now + 30 ms`: a socket wake then runs the timer about 25 ms early (r2's mutation alone could not reach `fire` on a socket wake: on the old code `fire` runs only from `on_timeout`, timer_ev.rs:764-768) | N: fire gate removed (`fire` on every pass) and `due_by = now + 30 ms` |
| L13 | **r3 new (G4)** | `event_active(C)` before the run; a persistent READ event A on a readable socket; one `event_base_loop(base, EVLOOP_ONCE)`: the order is [C, A] | evmap.c:434-436: the activation from `evmap_io_active_` inserts at the head of the active queue (`TAILQ_INSERT_HEAD` for that call only, via a flag to `event_queue_insert_active`; L3's mutation changes every activation, this one only fd activations) | N: top-of-pass snapshot drain removed (pre-poll activations run after the fd callbacks) |
| F1a | new | FdWatch read and an `EV_WRITE` event on one socket: both fire (data read, write callback ran) | timer_ev.rs:780 the FdWatch registration error ignored (watch made but never registered) | N: `sync_fd` uses only the changed source's interest |
| F1b | new | two `EV_READ` events on one fd: both run in one pass, the later-added first (evmap.c:346, 434) | evmap.c:346 `LIST_INSERT_HEAD` -> tail insert | N: fan-out oldest first |
| F1c | new | two events on one fd (READ and WRITE); `event_del` of the WRITE one: the READ one still fires on new data | evmap.c `evmap_io_del_` deletes the fd from epoll whatever remains (`res = 1` forced) | N: `remove_source` deregisters the fd although sources remain |
| F1d | new | FdWatch and an `EV_READ` event on one fd; drop the FdWatch: the event still fires; re-add a watch, free the event: the watch still fires | (old: two epolls; kill with) timer_ev.rs:807 deregister of another token's fd (`remove_source` deregisters every fd) | N: as F1c, for the FdWatch side |
| F1e-W | r3 new (G3); **r4: split from F1e (H4)** | an `EV_WRITE|EV_PERSIST` event on a socket with no reader and free send buffer (callback writes nothing): 5 calls of `event_base_loop(base, EVLOOP_ONCE|EVLOOP_NONBLOCK)` run the callback once each (5 in all) | epoll.c:284-285: `EPOLLET` added whenever the write interest is set (edge-triggered write: the 2nd call sees no event, count 1) | N: level re-arm MOD for READ only (r2's rule; write count 1) |
| F1e-R | **r4 (H4)**: the READ half of r3's F1e as its own test with its own mutations | an `EV_READ|EV_PERSIST` event on a socket with 1 unread byte (callback reads nothing): 5 calls of `event_base_loop(base, EVLOOP_ONCE|EVLOOP_NONBLOCK)` run the callback once each (5 in all) | epoll.c:284-285: `EPOLLET` added to the read registration (`read_change` sets `EPOLLIN`: `events |= EPOLLET` there; edge-triggered read: count 1) | N: step 4 (level re-arm) removed (read count 1); also killed by "step 4 for WRITE only" |
| F1f | **r3 new (G4)** | a persistent READ event A on a readable socket X; `event_active(C)` before the run; C's callback adds a one-shot READ event B on X; first `EVLOOP_ONCE` pass runs [C, A] (B not run), second pass runs B (and A); B ran once in all | event.c `event_add_nolock_` (2647-2652): after a successful `evmap_io_add_`, `event_active_nolock_(ev, ev->ev_events & (EV_READ|EV_WRITE), 1)` added (an added fd event is active in the current pass) | N: fan-out without the `fan_seq` bound |
| F1g | **r3 new (G5)** | one-shot READ events B, then A (A newer, runs first) on one readable socket; A's callback calls `event_add(B)`; one `EVLOOP_ONCE` pass runs A then B (B once); after it `event_pending(B, EV_READ, NULL) == 0` and `event_pending(A, EV_READ, NULL) == 0`; a further `EVLOOP_ONCE|EVLOOP_NONBLOCK` call runs neither | event.c:1647-1650: a non-persistent event is only taken off the active queue (`event_queue_remove_active`) instead of `event_del_nolock_` (B, A stay pending) | **r4 (H3)** N: evcompat one-shots disarmed eagerly before the callbacks AND the `event_add` no-op test made on `armed` only (IoWatch `set_armed` rule, timer_ev.rs:846-851: re-arm whenever `!armed`, ignoring `active`): A's `event_add(B)` re-arms the disarmed B, B still runs (its `active` bits were set at fan-out) and is left armed: `event_pending(B, EV_READ, NULL) != 0`, killed. (r3's N, eager disarm alone, is not killed: B stays active, so `event_add(B)` is still a no-op.) The S1 worker runs it and records the run |
| F1h | **r4 new (H2)** | two persistent READ events A, A2 on a readable socket X (1 unread byte; callbacks read nothing); `event_active(C)` before the run; C's callback does `event_del(A); event_add(A); event_del(A2); event_add(A2)`. First `event_base_loop(base, EVLOOP_ONCE)` pass: C runs, neither A nor A2; second call `EVLOOP_ONCE|EVLOOP_NONBLOCK`: both A and A2 run, once each (A2, re-added last, first: evmap.c:346 head insert). Passes on libevent: in pass 1 the queue is [C, A2, A] (C pre-poll, the fd activations appended by `evmap_io_active_`); C's `event_del` takes A and A2 off the active queue (`event_queue_remove_active`) and the re-add does not activate them, so neither runs; level-triggered epoll reports X again in pass 2 | epoll.c:284-285: `EPOLLET` on the read registration (the edge is consumed in pass 1; pass 2 sees no event: A and A2 run 0 times) | N: step 4 only after a callback of the fd ran (r3's rule: no callback of X ran in pass 1, so no MOD; pass 2 runs neither) |

`tests/rw31f_thread_cases.rs` (session thread and bridge, through `tr_session_thread`, `EvTimerMaker`, `FdWatch`;
runs on libevent in S0 and S1, natively from S2):
| id | r2 | golden | old-code mutation | new-loop mutation (S2 worker, on the S2 head) |
|---|---|---|---|---|
| T1 | unchanged | closures queued from 4 threads keep per-thread FIFO order and run on the loop thread | session_thread.rs:706 iteration reversed | N: work steal reversed |
| T2 | changed (mutation) | closure A on the loop queues B and arms a 0 ms timer: order A, B, timer | session_thread.rs:577 `event_active` -> `event_base_once(.., 1 ms tv)` (same-thread posts deferred: timer runs before B) | N: same-thread `activate` appended to a next-pass list |
| T3 | unchanged | Drop with 20 closures queued just before it: all run, in order, before Drop returns | session_thread.rs:701 steal only `pop_front()` | N: drain takes one entry |
| T4 | unchanged | the last queued closure arms a 30 ms one-shot timer; Drop returns only after it fired | session_thread.rs:669 second loop removed | N: second `run(0)` removed |
| T5 | unchanged | Drop with an `FdWatch` still registered returns after the 5 s Deadline, not later than 8 s x k | session_thread.rs:530 second loopexit removed | N: second loopexit removed |
| T6 | changed (mutation) | a timer started from another thread while the loop sleeps on a 30 s timer fires within delay + 200 ms x k, counted from after `start_single_shot` returned (HK-41 part b, 2026-11-22; never earlier than the delay, counted from before the call) | event.c:2752-2755 `notify = 1` (new heap top) removed | N: `deadline < sleep_until` comparison inverted |
| T7 | unchanged | an `FdWatch` added from another thread to a loop blocked with no other event serves a readable fd within 1 s x k (HK-41 part b, 2026-11-22: was 200 ms x k) | timer_ev.rs:786 `ev_ctl(&self.poll_ev, Some(None))` skipped | N: off-loop `sync_fd` deferred to the loop's next pass |
| T8 | changed; r3: landed form (D-10602), N reasoned (G7) | repeating 50 ms timer; an always-readable socket whose `FdWatch` callback sleeps 40 ms runs before the timer round in every pass: the 20th fire is at T0 + 1000 ms or later (>= 998 ms), the median of the 39 intervals of the first 40 fires is at most 60 ms (fixed, not x k: the discriminator; without drift one pass, 40-50 ms; with N-T8 two passes, >= 80 ms) and the 40th fire is at most 4 s x k after T0 (only a cap against a hang) (HK-41 part c, 2026-11-22: callback 20 -> 40 ms, median over 39 intervals, the fixed 2200 ms bound on the 40th fire withdrawn; HK-41 part b, 2026-11-22: median of the first 19 intervals <= 60 ms and 40th fire <= 2200 ms, fixed; before: 20th fire at most 1000 + 150 x k ms, which N-T8 survived at k = 2 and 4; as landed in S0: base 1003-1020 ms, mutated 1287 ms; r2's "helper posts a 30 ms closure" form is superseded) | timer_ev.rs:742 `deadline + every` -> `now + every` | the persistent re-arm exists only in the shared `fire` (timer_ev.rs:742); the new loop has no re-arm code of its own that could drift, and review 2's example ("`fire` takes `now` before the poll") does not kill T8 (poll returns at once, so the pre-poll and post-poll `now` differ by microseconds; the timer that becomes due during the 40 ms callback fires next pass either way). N: the same line on the S2 head, where only the native path runs it; recorded with this reason |
| T9 | changed (mutation) | 200 rounds: a closure queued from another thread to an idle loop runs within 1 s x k each, with a median round time of at most 50 ms x k (HK-41 part b, 2026-11-22: was 50 ms x k for every round) | event.c:3594 `is_notify_pending = 0` removed (only the first notify wakes) | N: `wake_pending` never cleared |
| T10 | new (S4c, not S0) | registry: a post that misses (after the entry is removed) is never run and is dropped on the posting thread; a post that landed before the removal and did not run is dropped on the dropping thread (thread id recorded by the closure's Drop); deterministic through a `#[cfg(test)]` hook between join and removal | no old-code counterpart: the window cannot be reached on libevent (an `event_active` keeps the second loop running, event.c:1981-1986, 3006-3031) | N: drain before registry removal |
| T11 | new; r3: own mutation (G7) | 10 000 rounds: from a helper thread, arm a timer with delay 0-2 ms while the loop sleeps on a 30 s timer; each fires within 1 s x k (the rounds over 50 ms x k are counted and printed) | event.c:2759 `if (res != -1 && notify && EVBASE_NEED_NOTIFY(base))` gains `&& (++skip_ctr & 1)` (a file-static counter: every second cross-thread arm that needs a wake does not notify; T6's single arm still wakes) | N: `sleep_until` written outside the `state` critical section (race; the stress run catches it) |

HK-41 (OWNER ruling, 2026-11-22; docs/audit/batches/C100/HK-41-note.md): what is product promise and what was test tolerance.
Product promise (unchanged, still tested): the loop is woken at most once per return from its poll (Invariant W, sec. 2.3;
libevent `evthread_notify_base` while `is_notify_pending`, event.c:2546-2548), so 100 cross-thread activations give 1 to
100 wakes, not fewer than activations (a loop that returns from its poll between two activations is woken again: that is
correct); stated as an inequality and tested by `ev_loop_wakes_at_most_one_per_poll_return` (HK-41 part c): Waker::wake
calls <= returns from a blocking poll + 1, at every moment; a timer never fires before its delay; a repeating timer is rescheduled from its deadline, so it drifts only as
libevent does (T8: no cumulative drift). Test tolerance (changed): the bounds on how late a wake or a fire may be on a
loaded host (T6 upper bound counted from after the call, T7 1 s x k, T9 each round 1 s x k and the median 50 ms x k, T11
1 s x k), the T8 bounds (median interval fixed at 60 ms; the 40th fire only a cap of 4 s x k, part c), and the "loop is blocked" waits of L6 and T7 (the polling
hook instead of a 100 ms sleep; in T6 and T11 the sleep stays: the hook is true while the loop is still in the poll that the
arm of the 30 s timer interrupts, and a wake pending then covers the next arm, which lets mutation N-T6 pass T6). The old T8 bound (1000 + 150 x k ms for the 20th fire) is withdrawn.

Registration (as landed): tests/mod.rs 449-450 (A98 450-451): `pub mod rw31f_golden;`, `pub mod rw31f_link;`. R1-R15
need no further mod.rs line: tests/rw31f_golden.rs includes the regress file by `#[path = "rw31f_migrated.rs"] mod
migrated;` beside the cases files, so it uses the adapter `ev` and flips with it (recommended to the S0b worker; if
it chose another file name, S0-goldens.md is the reference and this line follows it).
S0 also records the base measurements (C69 lateness, 200 runs; C77 pulse log) on the S0 commit.

### 3.3 libevent's own tests for the API evcompat re-implements (F7, D-698 (1); file `tests/rw31f_migrated.rs`, `mod regress`)
Migrated in S0 against the libevent-subset names (one import line, flipped to evcompat in S2), C lines above as `//|`
(not a 1:1 module, as port02c), passing on libevent first. Translation rules, the same on both builds: the legacy
global base (`event_set`, `event_dispatch`, `event_loopexit`, `event_loop`) becomes an explicit base;
`event_assign` on stack storage becomes `event_new` + `event_free`; `evutil_gettimeofday` becomes `Instant`;
`test_timeval_diff_eq` keeps its 50 ms tolerance with the upper bound scaled by k (port02c rule).
| id | regress.c test (line) | subject |
|---|---|---|
| R1 | test_event_base_new (1993) | base, persistent read, `event_del` + `loopexit(NULL)` in the callback, `event_base_loop(0)` returns 0 |
| R2 | test_loopexit (2034) | `loopexit(300 ms)` beats a 1-day timer; `got_exit` true, `got_break` false |
| R3 | test_loopexit_multiple (2067) | two pending exits, the earlier (200 ms) wins; the base runs on exit timers only |
| R4 | test_event_once (2796) | once on an fd, once 50 ms, once with no events returns < 0, once NULL tv and zero tv each run once with `EV_TIMEOUT`; called == 2101 |
| R5 | test_event_once_never (2836) | a 10 s once does not fire before a 75 ms loopexit; the base frees it |
| R6 | test_want_only_once (2400) | one-shot read fires once before a 300 ms loopexit |
| R7 | test_multiple_events_for_same_fd (2345) | READ and WRITE events on one fd (F1) |
| R8 | test_simpleread_multiple (341) | two READ events on one fd (F1) |
| R9 | test_nonpersist_readd (2162) | one-shot events re-adding each other in one `EVLOOP_ONCE` pass; `event_pending` |
| R10 | test_bad_reentrant (1812) | re-entrant `event_base_loop` returns -1; outer returns 1 |
| R11 | test_manipulate_active_events (1455) | `event_active` twice ORs the result bits (`event_pending`) |
| R12 | test_simpletimeout (613) | `EV_TIMEOUT` event fires 200 ms after `event_add` |
| R13 | test_persistent_timeout (650) | `EV_TIMEOUT|EV_PERSIST` event fires 6 times, then `loopexit(NULL)` from its callback |
| R14 | test_persistent_timeout_jump (669) | persistent 100 ms timer late by 300 ms fires once before a 50 ms loopexit |
| R15 | test_multiple (524) | one-shot write and read events on two fds re-added in their callbacks; all bytes arrive |
Out, with reason: test_free_active_base (1433: `event_base_free` with live caller-storage events; with `event_new`
the libevent build would need `event_free` after the base is gone, a use after free, or leak under ASan),
test_event_remove_timeout (1950) and test_event_pending (2861) (fd timeouts and `event_pending` with a tv are not in
the subset; no caller), test_loopbreak (2115), test_priorities (2273), test_priority_active_inversion,
test_active_later (1858), test_event_new_selfarg (1488) (functions not provided), test_simpleclose* (473; port02c
`test_simpleclose_rw` covers the bridge read side; the close variants use `EV_CLOSED`/`EV_ET`, not provided).
The subset's behaviour without a regress test of its own (fd once freed by `event_base_free`, registry misses) is
covered by the S1 unit tests of ev_loop.rs.

### 3.4 link.rs (D-10600 Q3; F8)
- Landed in S0 as tests/rw31f_link.rs (f56272b1): `evbuffer_round_trip` and `evhttp_new_succeeds`, same names,
  against the Rust replacements, with the original body (link.rs:8-23, 54-63) quoted above as `//|` lines.
  D-10602: `evbuffer_round_trip` keeps its name and the round-trip assertions; its two assertions that cannot be
  expressed (`assert!(!buf.is_null())` after `evbuffer_new`, `assert_eq!(evbuffer_add(..), 0)`) are written above the
  test, with the C/Rust lines quoted, as "no counterpart (a Vec cannot be null; push cannot fail)", and the same
  sentence goes into the unit record; the original stays byte-identical in the non-member crate (Q-A) and keeps
  running there. evbuffer is the `Vec<u8>` model of rpc_http.rs (rpc_http.rs:13-15: bytes removed from the front as
  `evbuffer_remove`): new (non-null) -> a `Vec`; `evbuffer_add` -> `extend_from_slice` (0); `get_length` -> `len`;
  `evbuffer_remove` into a 32-byte array -> copy and drain the front (n == len); content equal; length 0 after.
  `evhttp_new(base)` -> `rpc_conn::HttpServer::start(host, base, listener)` on a 127.0.0.1:0 listener with the test
  host of rw31d_conn_core.rs: `is_some()`; drop = `evhttp_free`; then the base is freed. Both pass on the old code
  (S0, base from tr_libevent_sys) and unmodified after S2 (the import line flips).
- `zero_timeout_timer_fires_once` continues as L9, byte-identical: recorded as a move (old path, new path, diff of the
  body = empty).
- Nothing in link.rs is retired. After S3 the original file stays, unchanged, in `crates/tr-libevent-sys` outside the
  workspace (D-10601 Q-A); its 3 tests run with `scripts/dev.sh cargo test --manifest-path
  crates/tr-libevent-sys/Cargo.toml` (CMake build of libevent in the container, about 1-2 min), written in
  crates/README.md and run once for the gate record (sec. 4 S3).

### 3.5 Tests added later
S1: `mod native` of the loop cases (thread cases from S2); ev_loop.rs unit tests (Poll take-out and restore after a
panicking callback; -1 on re-entrant and concurrent run, the concurrent one from a second thread running no callback;
Waker coalescing; registry miss of every key-only function; `event_base_free` with pending once/fd/timer events frees
them outside the lock; key counter never reuses; the `fire` gate; r3: `event_new` with `EV_SIGNAL`/`EV_ET`/`EV_CLOSED`
or `None` returns null (G10); `event_pending` with a non-null `tv` leaves it untouched (G2); `for_base` on a dead
native key panics (G9, `#[should_panic]`); `event_del` of a sibling Ev event from an earlier fan-out callback skips it,
and `event_del` of a queued `Activation::Event` removes it (G5); the level re-arm skips a fd entry whose token changed
(G3); r4 (H6): "cross-thread `event_free` racing the turn of a collected Ev source never runs the callback after
`event_free` returned" (a helper thread frees the event in a loop of 10 000 rounds while the fan-out reaches it; the
callback records an epoch that `event_free`'s return bumps; assertion: no callback run observes the bumped epoch), and
the same for a queued `Activation::Event`; r4 (H2): a ready fd with no callback run in the pass still gets the level
re-arm MOD (through `registered_for_test`-style hook counting MODs)). r4 (D-10603 per-file counting): every S1 unit
test that contains an `unsafe` block (calls of the evcompat `unsafe fn`s) lives in `tests/rw31f_ev_loop_unit.rs`,
included by `#[path]` from rw31f_golden.rs (no mod.rs line, as R1-R15); tests that need only safe items may stay in
ev_loop.rs. So ev_loop.rs's per-file count is its production +9. S4c: T10; R1 test (a curl-like thread queues 10 000 closures while the loop thread holds `&mut
tr_session` in a callback; Miri on the session-less registry test, ASan otherwise); registry miss tests for
queue/run/unique_lock. S4d: DNS tests for the two call sites (numeric host, non-UTF-8 name byte, `gai_strerror` text).
S4a: none new (4 in-crate tests and rw31e_daemon cover the stop paths).

### 3.6 Test lines that change (each with its reason; no test removed or weakened)
| line | change | reason |
|---|---|---|
| the 14 `use tr_libevent_sys..` lines of sec. 1.5 | `use crate::ev_loop::evcompat::..` (same names) | the crate is gone (D-10600 Q2; bodies byte-identical, diff proof in the S2 record) |
| watchdir_test.rs:220, lpd_test.rs:217 | `tr_libevent_sys::` -> `crate::ev_loop::evcompat::` | path-qualified type of the removed crate |
| rw31f_golden.rs adapter `ev` (`pub(crate) use tr_libevent_sys::*`, as landed; new in this unit) | the one import line flips to evcompat in S2; loop cases, migrated R1-R15 and rw31f_link.rs use it through `super::ev`/`rw31f_golden::ev` and flip with it | same; every instance keeps running |
| crates/tr-libevent-sys/tests/link.rs | 3 tests migrated (sec. 3.4); the file stays byte-identical in the non-member crate | D-10600 Q3, D-10601 Q-A |
Daemon in-crate tests, difftest `lib_regress`, shim/conc.rs `raw_lock_unlock_across_calls`, all other bodies: unmodified.

## 4. Stages

Common: every stage builds and passes its own tests alone; the COORD gates the batch (D-626); one final full G-set
over S0-S5 plus a checkpoint on the S3 head (G0, full ASan, hang loops 90, daemon loops 390, race 500, close 300, W22
50/50); a checkpoint failure stops S4 merging until explained (D-10600 Q4). "D-647" column: granted = in D-10600's
list (inflight-C.txt C100 grant), C100 file = on C100's own file list, NEW = needs an OWNER range (sec. 7 Q-C).

### S0 goldens and migrated tests on the old code
- Landed part (f56272b1): tests/rw31f_loop_cases.rs (L1-L10 + harness), tests/rw31f_thread_cases.rs (T1-T9),
  tests/rw31f_golden.rs (adapter `ev`), tests/rw31f_link.rs (2 link tests), tests/mod.rs 449-450. Remaining (S0b,
  Appendix A + B + C): L5 re-mutation, L5b, L11, L12, L13, F1a-F1h (F1e as F1e-W and F1e-R, r4), the SAFETY wording
  of the rw31f `run` helper (r4, H5), T2/T6/T9/T10-note/T11 per the tables, R1-R15 in
  tests/rw31f_migrated.rs (included by `#[path]` from rw31f_golden.rs, no mod.rs line). Records: base measurements.
  D-647: granted (new rw31f_*.rs, mod.rs 449-450 / A98 450-451 insert).
- A98/B99 files: tests/mod.rs (different line). Before A98: yes.
- Unsafe: production 0; tests: landed +15 (D-10602); remaining about +35 (libevent calls in unsafe blocks in L5b-L13,
  F1a-F1g, T11 and R1-R15, C callbacks); S0 in all about +50. Soundness: C callbacks get `arg` pointers to values that
  outlive their `event_free`.
- Risk: low; timing goldens flake under load: bounds scaled by k, measured at load < 20 (D-19005).

### S1 the loop beside libevent
- Files and changes:
  - new src/ev_loop.rs (LoopSched, EvLoop, run, active queue, ActiveEvent, evcompat on native bases, unit tests);
    lib.rs block between 139 and 144; LEDGER.csv row. D-647: granted.
  - timer_ev.rs 476-1105 (granted): `Bridge::new_native(key)` (registered in `BRIDGES`, no libevent event, `waker`);
    `native` flag with branches in `add_source` (771-795), `add_io` (823-836), `rearm_timer_event` (702-715: wake rule
    instead of `ev_ctl`), `remove_source` (797-818: no `ev_ctl`); `Bridge::find`; per-fd registration (sec. 2.4:
    `add_source`, `remove_source`, `add_io`, `set_armed`, `sync_io` -> `sync_fd`, `dispatch_ready` split into the
    libevent-path wrapper and `dispatch_ready_events`); `SourceKind::Ev`; `Armed.target` and the `fire` call site
    (759) with the post-poll `now` argument (G10); closures dropped after `state` is released in `remove_source`.
    `for_base` keeps creating libevent bridges only (a native key is found in the registry first, so `event_new` is
    never called on a native key) and asserts `key & KEY_BASE == 0` before the libevent branch (G9). r3 additions in
    the same range: fan-out with `fan_seq` bound and Ev `active` bits, lazy deletion of Ev one-shots, level re-arm of
    the full union under `state` with the entry-token check (G3-G5), `Running::Event(id)` (G5),
    `registered_for_test` on the fd entry (G11).
  - tests: rw31f_golden.rs second adapter `native` (loop cases, F1a-F1g and R1-R15 on evcompat; the thread cases go
    through the libevent session thread until S2).
- Not "additions only": the libevent-driven path changes in the per-fd registration and the drop-after-unlock rule;
  every existing bridge test (sec. 3.1) passes on S1 alone, and the S1 review compares the epoll call sequence for
  one source per fd (unchanged).
- A98/B99 files: none. Before A98: yes.
- Unsafe: production +9 (sec. 2.5: 6 evcompat `unsafe fn` declarations, 2 callback blocks, `EvLoop::run`; ev_loop.rs
  0 -> 9); tests about +6 (r4: the S1 unit tests with `unsafe` blocks in tests/rw31f_ev_loop_unit.rs, incl. the H6
  race test; the `native` adapter reuses the cases files, whose blocks are counted once).
- Record (D-10603): the S1 record states that `event_new`/`event_base_once` (store a C callback and its `arg`),
  `event_add`/`event_base_loopexit` (read a caller `*const timeval`) and `event_base_loop`/`event_base_dispatch`/
  `EvLoop::run` (raw base key under the loop-thread contract, sec. 2.1) are `unsafe fn` because they take raw pointers
  whose validity or thread use only the caller can vouch for; their `unsafe` keywords and the test blocks that call
  them are the price of keeping that obligation with the caller, not a regression; the per-file table below, measured
  before and after the stage.
- Risk: medium (the live bridge changes); S1 has its own code review and drop review.

### S2 the flip
- Files and ranges (port / A98 where different):
  - C100 files: session_thread.rs (whole: 3, 182, 204-431, 459-467, 500-579, 615-713, 750-776); shim/conc.rs 285-294;
    peer_io.rs:36; tr_lpd.rs:20; watchdir_inotify.rs:43; session.rs 4539 (A98 4540, driver range);
    tools/difftest/src/lib_dht.rs 18, 121, 165, 183, 188.
  - granted: timer_ev.rs 97, 476-1105; utils_ev.rs 62-88, 134-139 (note), 160, 175-219; session.rs 1968 (A98 1969),
    3799 (A98 3800); sys_net.rs 8; net.rs 1401; announcer_http.rs 36; rpc_conn.rs 29; tr_udp.rs 30; daemon.rs 16;
    daemon_posix.rs 18; the 16 test lines of sec. 3.6; the rw31f_golden.rs adapter import line.
  - granted by D-10601 Q-C: timer_ev.rs:127 (`EvTimer::new_raw`: `Bridge::find`, F12).
- Deleted in S2 from timer_ev.rs: `ev_ctl`, `poll_ev`/`timer_ev`, `on_poll`, `on_timeout`, `free_events`, the libevent
  branch of `rearm_timer_event`, the `native` flag.
- A98/B99 files touched: session.rs (A98, B99), daemon.rs, announcer_http.rs, watchdir_inotify.rs, test_fixtures.rs,
  watchdir_test.rs, dht_test.rs (B99, single lines elsewhere). On A98.
- Unsafe: production -24 (session_thread.rs 21 -> 4: evthread 9, make_event_base 1, event_new 1, event_active 1,
  loopexit 2, ToggleLooping 1, event_base_once 1, on_work_available_static 1 go; the 2 loop blocks stay as
  `unsafe { loop.run(..) }`, G1; timer_ev.rs 9 -> 6: ev_ctl, for_base event_new block, free_events; utils_ev.rs 7 -> 3:
  4 deleter blocks; `free_old` keeps its block with the ZST note). Tests 0 (bodies unmodified; blocks around now-safe
  calls stay). D-685: the removed keywords had raw libevent calls or raw-pointer derefs; the replacements take keys
  that are never dereferenced; every function whose caller carries an obligation (stores a C callback, reads a caller
  `timeval`, enters the loop) stays `unsafe fn` (review 2 G1/G2). r4 (H1 (d), H5): the safe wrappers that already
  enter a loop today (`EventBase::dispatch`, `session_thread_func`, the test helpers) keep their form with the
  discharge listed in sec. 2.1; no new safe wrapper is added; callbacks registered by safe code (RES-1) remain outside
  what any loop-entry caller can vouch for. The S2 record lists the test helpers' SAFETY notes as stale text
  (unmodified-test rule) and states the D-10603 sentence of S1 for the kept loop blocks.
- Risk: high (every timer, socket, RPC and daemon path). Gate: full G-set (G0, GS all + u7, GRPC, GW, GPe, GL, GK, GA,
  GDC NO_CACHE), full ASan, hang loops 90, lateness and pulse equal to the S0 measurements.

### S3 wiring removal; `tr-libevent-sys` becomes a non-member crate (D-10601 Q-A)
- Files: crates/tr-libevent-sys/Cargo.toml (C100 file: `[workspace]`, literal package fields and build-deps, sec. 1.4)
  and a new crates/tr-libevent-sys/Cargo.lock (generated offline from vendor/); build.rs, src/, tests/link.rs
  byte-identical (diff proof in the record); crates/libtransmission/Cargo.toml:25, crates/daemon/Cargo.toml:15,
  tools/difftest/Cargo.toml:12 (dep removed); root Cargo.toml 4 (`exclude = ["crates/tr-libevent-sys"]` after it) and
  14 (`cmake` removed), Cargo.lock regenerated, vendor/ unchanged (vendor/cmake kept for the non-member crate) (C100
  Cargo wiring, D-10601 Q-C); scripts/miri.sh 26, 42, scripts/asan-leaks.py 27 (granted); tools/u10d/Cargo.lock 139,
  315 (granted, diff = libevent removal only); crates/README.md 54-57 (granted: reworded, with the one command);
  .cargo/config.toml:10 vendor-recipe comment (granted by D-10603 Q-E: comment only, no config key change).
- Vendor recipe (D-10603 Q-E): the comment at .cargo/config.toml:10 becomes "regenerate with `cargo vendor --locked
  --sync crates/tr-libevent-sys/Cargo.toml vendor` after any Cargo.lock change (root or tr-libevent-sys), same
  commit"; crates/README.md 54-57 repeats it. Proof, once, in the S3 worktree only (never in the main checkout), after
  the new root and tr-libevent-sys Cargo.lock files exist: `scripts/dev.sh cargo vendor --locked --sync
  crates/tr-libevent-sys/Cargo.toml vendor` exits 0, then `git status --porcelain vendor/` prints nothing (no file
  added, removed or changed; in particular vendor/cmake stays). Both commands and outputs go into the S3 record. If the
  command fails (e.g. it needs the network inside the container) or `git status` shows a change, the S3 worker stops
  and reports to the COORD; no other recipe is written without an OWNER ruling.
- D-10601 Q-A conditions, each with its evidence in the S3 record:
  1. no libevent symbol in the release daemon: `scripts/dev.sh bash -c 'nm target/linux/release/transmission-daemon |
     grep -cE " [A-Za-z] (event_|evthread_|evutil_|evbuffer_|evhttp_|bufferevent_|evconnlistener_)"'` prints 0 (the C
     symbols are unmangled; the evcompat Rust functions are mangled `_ZN..` names and do not match), and `cargo tree
     -p daemon -i tr-libevent-sys` reports the package as not found;
  2. no build of it in a G0 log: `grep -cE "Compiling (tr-libevent-sys|cmake) " <G0 log>` = 0 on the S3 head's G0
     (ci.sh and the Docker image build the workspace only);
  3. one documented command runs its tests: `scripts/dev.sh cargo test --manifest-path
     crates/tr-libevent-sys/Cargo.toml` (crates/README.md); one passing run (3/3) is in the gate record;
  4. final fate: DC-04 (S5 writes the pointer into the DC-04 entry).
- A98/B99 files: none. Needs S2.
- Unsafe: 0 counted (crates/tr-*-sys are outside count-unsafe).
- Risk: low-medium; GDC NO_CACHE proves the image builds. Checkpoint gate on the S3 head (Q4).

### S4a daemon native (UNS-19 rest, DEV daemon.257 final form)
- Files: daemon.rs 105-165, 633-651, 800-806, 870-929 (tests 1027-1189 unmodified); daemon_posix.rs 1-18, 77-199
  (granted); timer_ev.rs 1044-1063: `FdWatch`, `FdWatch::new` `pub` + doc comment (G6; inside the grant 476-1105).
- r4 (H5): daemon.rs `THREAD_BASES` thread-local in the `EventBase` block and the `SigGuard::new` key check
  (sec. 2.8); new test module appended after daemon_posix.rs:312 if Q-G is granted.
- Q-D (D-10601): AssertSend form, counts of sec. 2.8 (r4: S4a -9 against -6 for the C-callback form); the S4a record
  restates both counts as measured by scripts/count-unsafe.sh on a scratch build of each form, and the cross-thread
  drop review confirms create/use/drop on the loop thread; if either fails, the S2 form stays and the record says so.
- Unsafe: production about -9 (r4, H7 (a)): daemon_posix 14 -> 10 (`poll_fd_cb` decl, `&mut *arg`, del/free,
  `as_ref`, `event_new`, `event_add` go (-6); `unsafe impl Send for SendPtr` and the state deref come in (+2); the
  loopexit block stays (G2)); daemon.rs 23 -> 18 (-5): EventBase new/free 2 (dispatch stays, G1), TimerEvent 1,
  event_new/add 2, periodic_update_cb decl 1 go (-6), and the `#[cfg(test)]` extern C shim kept for the unmodified
  test at daemon.rs:1124 comes in (+1); count-unsafe.sh counts per file and that shim is in daemon.rs, so it is not a
  tests-figure item (r3 booked it under tests). The `THREAD_BASES` check adds none.
- Risk: medium (signal and stop timing; W22, close-http 300, race 500, signal parity).

### S4b RS-12 driver spots
- Files: tr_udp.rs 63-78, 205-327, 428-431, 507-510 (granted within 55-79, 205-330, 410-520); tr_lpd.rs 890-905,
  955-972 (C100 file). The `open_udp_socket(family)` twin is not done (D-10601 Q-B: RS-12 skip, sec. 2.9; tr_udp.rs
  363-409 not granted and not touched).
- Unsafe: production -2 (tr_lpd closure block + extern decl; tr_udp `event_callback` becomes `unsafe fn on_readable`,
  keyword count unchanged; r1's -3 corrected).
- Risk: low-medium (GS u7-dht/lpd/utp, GL dht, dht/lpd/udp tests).

### S4c session loop registry: R1, item 3, base without the session
- Files: session.rs 1940-1962 (A98 1941-1963), 2018-2026 (A98 2019-2027), after 8420 (A98 8494), optional 6866-6870
  (A98 6867-6871) (granted); session_thread.rs (registry, Drop order, T10 hook; C100 file); rpc_server.rs 636-650,
  2136-2140, 2244-2248 (granted); peer_io.rs 1151-1166 (C100 file); tr_udp.rs 63-68 (granted).
- Unsafe: production -6 (r4, H7 (b): session -2, rpc_server -3, peer_io -1, tr_udp 0: the one block in
  `watch_udp_socket` (tr_udp.rs:66-67) also covers the closure's call of `on_readable`, which S4b makes an `unsafe fn`
  (sec. 1.2); after the registry lookup the block stays for that call; unique_lock 0), -7 with the optional
  tr_sessionClose site.
- Risk: medium (cross-thread hand-off on every curl chunk since BUG-94 S10; Miri on the session-less registry test).

### S4d getaddrinfo
- Files: sys_net.rs 1784-1860, announcer_udp.rs 1778-1860, tr_dht.rs 1400-1475 (granted; ranges taken on A98's head).
- Unsafe: production -7.
- Risk: low-medium.

### S5 records
DEVIATIONS/UPSTREAM_BUGS/LEDGER rows (sec. 6, LEDGER row of ev_loop.rs), PLAN RW-31f status and its "What" text
(shim::Mutex raw API kept, PLAN-units-rewrites.md:314), new PLAN entry RW-19c (track A: items 1, 12 and the data part
of 3 with their texts moved from RW-19, the registry as prerequisite; D-10600 Q1), UNS-19/RS-12/RW-19 status lines, the
move record of L9, the stale comment daemon.rs:1105, D- entries.

Total (r4, H7): production about -39 (S1 +9, S2 -24, S4a -9, S4b -2, S4c -6, S4d -7; range -36..-46, -40 with the
optional tr_sessionClose site); tests about +57 (S0 about +50 of which +15 landed, plus about +2 for F1e-R/F1h; S1
about +6 in tests/rw31f_ev_loop_unit.rs; S4c a few; range +45..+70). r3 had -41 / +55: H7 (a) moves the daemon.rs
test shim from tests to daemon.rs (+1 production, -1 tests), H7 (b) keeps the tr_udp block (+1). r2 had -50 / +60; the
difference to r2 is G1 (+3 declarations, 2 session loop blocks and the daemon dispatch block stay) and G2 (+2
declarations, the daemon loopexit block stays).

Per-stage and per-file table (r4, H7, D-10603; scripts/count-unsafe.sh per file; base = port 94df0eef as measured by
review 3; "after" columns are estimates that each stage record replaces by its measured before/after):
| file | base | S1 | S2 | S4a | S4b | S4c | S4d | after | delta |
|---|---|---|---|---|---|---|---|---|---|
| ev_loop.rs (new) | 0 | +9 | | | | | | 9 | +9 |
| session_thread.rs | 21 | | -17 | | | 0 (registry adds none) | | 4 | -17 |
| timer_ev.rs | 9 | | -3 | | | | | 6 | -3 |
| utils_ev.rs | 7 | | -4 | | | | | 3 | -4 |
| daemon_posix.rs | 14 | | | -4 | | | | 10 | -4 |
| daemon.rs | 23 | | | -5 | | | | 18 | -5 |
| tr_lpd.rs | 12 | | | | -2 | | | 10 | -2 |
| tr_udp.rs | 12 | | | | 0 | 0 | | 12 | 0 |
| session.rs | 261 | | | | | -2 (-3 optional) | | 259 | -2 |
| rpc_server.rs | 8 | | | | | -3 | | 5 | -3 |
| peer_io.rs | 41 | | | | | -1 | | 40 | -1 |
| announcer_udp.rs + tr_dht.rs | 13 + 44 | | | | | | -7 (split measured by S4d) | 50 | -7 |
| production per stage | | +9 | -24 | -9 | -2 | -6 | -7 | | **-39** |
| tests (src/tests/*.rs) | | S0 about +52 (landed +15), S1 about +6 | 0 | 0 | 0 | a few | 0 | | **about +57** |
Unchanged per file by design: sys_net.rs (the `sys_event_add` block stays, G2), rpc_conn.rs, watchdir_inotify.rs
(imports only). Each stage record carries this table's rows for its files, measured before and
after (D-10603), with the S1 sentence on why the `unsafe fn`s stay.

## 5. PD-7 conditions (D-19029 (4), RW-31-gonogo.md sec. 4)

- Lock-enabled base where a libevent base still exists (S0, S1): session base (session_thread.rs:404-409), daemon base
  (daemon.rs:803); every S0 golden with a cross-thread step calls `tr_evthread_init` first. From S2 there is no lock
  mode: every cross-thread entry takes the bridge `state` mutex and follows the wake rule of sec. 2.3.
- Cross-thread drop review points (a separate drop review per stage): (1) `Bridge` Arc drop on any thread: closes the
  Poll and Waker; (2) `FdWatch`/`IoWatch`/`EvTimer`/evcompat `event_del` off the loop thread wait for a running
  callback with the lock released; removed closures are dropped after the lock is released (sec. 2.4); (3)
  `tr_session_thread_impl::drop` in the order of sec. 2.7 (registry removal after the join, then the work event, then
  the drain); (4) `event_base_free`/`EvLoop` drop clear queue, once events, events, timers and sources outside the
  lock; (5) a wake after the loop is gone writes the Waker's own eventfd; (6) daemon: the guard owns `SigState`, the
  watch closure only points to it, the state is freed after the watch and outside any bridge lock; the `SendPtr` is
  created, used and dropped on the daemon loop thread only (sec. 2.8, D-10601 Q-D); (7) r3: a callback that
  `event_del`s or frees a sibling Ev event of the same fan-out or a queued activation: the sibling is skipped by its
  `active` check, its closure is dropped after the lock (sec. 2.2, 2.4); (8) r3: the level re-arm never touches a fd
  entry whose token changed (a closed and re-registered fd).
- Loop thread (G1): every loop entry is `unsafe fn` with the loop-thread contract (sec. 2.1, r4 wording); each stage's
  review checks the SAFETY of every loop-entry block it adds or keeps (session thread 2, daemon dispatch, difftest loop,
  tests) and the discharge of every safe wrapper of the sec. 2.1 table (r4, H5); RES-1 is recorded, not fixed (H1).
- Cross-thread drop review point (9), r4 (H6): a cross-thread `event_free`/`event_del` never returns between a turn's check and its call (one critical
  section, sec. 2.2); a callback that frees its own event keeps running on its clone.
- Rule (F5): no closure registered on a loop (FdWatch, IoWatch, EvTimer callback, ActiveEvent, once) captures a strong
  `Arc<Bridge>`/`EvLoop` of that same loop; it uses the base key (registry lookup) or a `Weak`. Each stage's review
  checks every closure it adds.
- No blocking call under a lock: the `Poll` is taken out of its mutex before `epoll_wait`; callbacks run with no bridge
  lock; `Waker::wake` and `epoll_ctl` are non-blocking; `REG` is held only for a push and a producer step; the session
  close path joins with no session lock held (session.rs:6866-6892); `is_looping_mutex_` released before the second
  loopexit and the join (BUG-84); closure drops (which may block, e.g. `SigState`) happen after unlock.
- Hang loops: 90 runs with stacks in the reduced no-ptrace form (D-19052 (c), D-10302; a copy
  docs/audit/batches/C100/hang-loop.sh of C97's with the rw31f ids): rw31f goldens 15 (incl. T11 3), timer_test RW31_*
  10, port02c_timer_regress 8, rw31c_bridge_io 8, rw31c_peer_io 8, rw31d_conn_core 8, rw13a 15, rw31e_daemon 8,
  close_http 5, w22 5 = 90. Plus the daemon loops of ci-logs/C97g2-loops.sh (390, race 500, close 300).
- rw13a open finding (D-19029 (5)): rw13a 15 times in the hang loops, 50 serial runs on base and head (C77 method)
  and the pulse-interval experiment; one no-result hang stops the unit until it has stacks and a cause.
- Timer lateness and pulse interval: S2's gate repeats the S0 measurements; accepted when p50/p90/p99/max and the count
  over 100 ms lie within the base's own spread (two base runs) and the pulse p50 stays 500 +/- 1 ms with max no higher
  than the base's.

## 6. Expected deviation rows, UPSTREAM_BUGS candidates, suspected port bugs

DEVIATIONS (new rows take the next free number of their file):
- session_thread: new row "the session thread runs the Rust loop (ev_loop.rs): work event = ActiveEvent, event_base_once
  (NULL tv) = immediate activation, event_base_loop = run, loopexit = immediate Exit activation; order kept"; new row
  "tr_evthread_init and its helpers have no equivalent; tr_evthread_init stays as a no-op entry"; new row "Drop:
  registry removal and work-event free between the join and the drain"; .002 and .003 withdrawn; .012 reworded (the
  drain follows the registry removal); .005 reworded.
- timer_ev: .004, .005, .007, .008 reworded (no libevent outer driver; no cached loop time); new row "per-fd
  registration: several sources on one fd share one epoll registration, newest-armed first (evmap)"; new row "the due
  batch is fixed before the fd callbacks of a pass (upstream: timeout_process before event_process_active; the old
  bridge deferred the batch when a callback re-armed, event.c:2692-2704)"; new row "evcompat once/loopexit timers with
  a non-zero tv share the deadline heap: a tie with a bridge timer fires in arming order"; new row "EvTimer::new_raw on
  an unknown base never starts (Bridge::find)". .007 (eager disarm of fired one-shot directions) stays scoped to
  IoWatch: evcompat one-shots are deleted at their own turn as libevent (G5), so no widening.
- utils_ev: .001, .002 reworded (evcompat ZST key types); .003 withdrawn (evhttp_unique_ptr no-equivalent); .004 kept.
- ev_loop (new file): rows for the subset (sec. 2.5 "not provided" list), the keys, `event_add` with a tv on an fd
  event returning -1, `event_base_got_break` always 0; r3: `event_new` returns null for `EV_SIGNAL`/`EV_ET`/`EV_CLOSED`
  or a `None` callback; `event_pending` never writes `tv`; a non-zero-tv `loopexit` sets `got_exit` when its `Exit`
  activation runs (later in the same pass), not in the timer callback as libevent's `event_gotterm` (no caller reads it
  during a pass) (G10); loop entries and `event_add`/`event_base_loopexit` are `unsafe fn` (Rust contract, no
  behaviour change); r4: RES-1 (sec. 2.1) as a row here only if the OWNER homes it as a DEV row (Q-F).
- daemon (r4, H5): row "`SigGuard::new` returns `EINVAL` for a base key not made by `EventBase::new` on the calling
  thread (Rust-only check; upstream has no such case)".
- daemon: .257 reworded (sec. 2.8 proof); .258 withdrawn; daemon_posix.006 reworded (the signal Poll fd is a watch).
- tr_udp / tr_lpd: rows for the closure callbacks (RS-12); tr_udp.116 kept. No row for `open_udp_socket`: it is not
  done; S5 records the RS-12 skip "kept: merging the twin departs from upstream's structure" with upstream
  tr-udp.cc:170-214 / 216-261 and port tr_udp.rs 363-436 / 440-515 (D-10601 Q-B).
- announcer_udp / tr_dht: rows for `sys_getaddrinfo`.
- session: row for the loop registry (R1) and the queue/run miss rule.
- rpc_server (F12): row "start_retry_timer is made by a fresh `EvTimerMaker` on the session's base, not by
  `session->timerMaker()`; the session's maker is an `EvTimerMaker` on the same base (session.rs:8339, 8361), so the
  timer is the same; a test that put a different `TimerMaker` into `timer_maker_` (session.rs:3744) would not reach
  this timer (the S4c worker greps for such a test and lists the result)".
UPSTREAM_BUGS: no new row expected; UB-daemon-001 stays (upstream's), text may cite the Rust mechanism.

Suspected port issues (COORD asks the OWNER for numbers if wanted), unchanged from r1: P1 (`release_base` only from
`EventBaseDeleter`; gone by construction in S2), P2 (R1, fixed in S4c), P3 (`event_base(&mut self)` reached through
raw pointers at peer_io.rs:1153, tr_udp.rs:67, rpc_server.rs:2246; S4c removes the deref). New: P4 (queue after the
session thread is gone, sec. 2.7: today `unwrap()` on a `None` `session_thread_` or a use after free when the curl
thread races `tr_sessionClose`; fixed by the S4c miss rule; no failure seen).

## 7. Open questions for the OWNER (r4)

Q1-Q6 of r1 are ruled by D-10600, Q-A..Q-D of r2 by D-10601 (Q-A: non-member crate with conditions, sec. 4 S3; Q-B:
RS-12 skip, sec. 2.9; Q-C: ranges granted; Q-D: AssertSend if lower and confined to the loop thread, chosen in sec.
2.8 with the counts), Q-E of r3 by D-10603 (comment only, `--sync` of the tr-libevent-sys Cargo.toml, proven once in
a C100 worktree; sec. 1.4, 4 S3). The r2 text of Q-A..Q-D and the r3 text of Q-E are kept below for the record.
New in r4:
- Q-F (home of RES-1, H1 (c); COORD asks): `Timer` callbacks are `!Send` and registered by safe code on any thread
  (sec. 2.1). Where is it recorded: (1) a DEV ev_loop row (S5 writes it; a known residual of the port, no unit), or (2)
  a PLAN UNS item (a future unit with the candidate fixes: `Send` bound on `Timer::set_callback`, or a creation-thread
  check in `EvTimer::start`; both change the timer.h mirror)? Recommendation: (2), with the DEV row as a pointer to it,
  since the fix is a real API change and needs its own design.
- Q-G (range, H5): a new `#[cfg(test)] mod rw31f_sigguard_tests` appended after daemon_posix.rs:312 for the
  `SigGuard::new` key check (sec. 2.8). Grant, or the check ships tested by a scratch run recorded in S4a only?
  Recommendation: grant (a test module only; no production line outside 77-199).

r3 question (ruled by D-10603):
- Q-E (range): `.cargo/config.toml:10`, the vendor-recipe comment "regenerate with `cargo vendor --locked vendor`", is
  wrong after S3 (that command would delete vendor/cmake, which the non-member crate needs). Grant the line (it
  becomes `cargo vendor --locked -s crates/tr-libevent-sys/Cargo.toml vendor`), or leave it and write the full recipe
  only in crates/README.md 54-57? Recommendation: grant (one comment line; the file is the first place a maintainer
  looks).

r2 questions (ruled by D-10601):
- Q-A (option K, F8): keep `crates/tr-libevent-sys` as a non-member test crate so its original C tests stay byte-
  identical and run on demand. Cost: root Cargo.toml `exclude = ["crates/tr-libevent-sys"]` (line 4) and `cmake`
  kept in `[workspace.dependencies]` or written into the crate's own Cargo.toml; `[workspace]` in its Cargo.toml and
  its own Cargo.lock; `vendor/cmake` kept (the vendor regeneration recipe gains `-s crates/tr-libevent-sys/Cargo.toml`);
  run: `scripts/dev.sh cargo test --manifest-path crates/tr-libevent-sys/Cargo.toml` (CMake build of libevent, about
  1-2 min in the container); crates/README.md section reworded instead of removed; not in ci.sh (on demand) unless
  the OWNER wants a CI step. Benefit: the three original tests keep running against the C library (they test
  libevent, not our code; their migrated copies test our replacements). Recommendation: K. The cost is four small
  wiring edits and no runtime cost, upstream/third-party/libevent stays in the tree anyway for the difftest C++
  reference, and it makes "no test removed" literally true for the user's rule.
- Q-B: the RS-12 `open_udp_socket(family)` twin merges the two upstream blocks of `tr_udp_core::new` (363-436,
  440-515) into one helper. It needs tr_udp.rs 363-409 beyond the grant and is a 1:1 deviation in an upstream-mirror
  file. Take it in S4b (range 363-409 granted), or leave it out of RW-31f (S4b then changes only the watch lines and
  `event_callback`; the twin goes back to RS-12 as not done)? Recommendation: leave it out (no unsafe gain, structure
  change only).
- Q-C: new D-647 ranges beyond D-10600: timer_ev.rs:127 (S2); tools/u10d/Cargo.lock 139, 315 (S3); crates/README.md
  54-57 (S3); tr_udp.rs 363-409 (S4b, only if Q-B is yes). Root Cargo.toml lines 4/14 are taken as C100's "Cargo
  wiring"; confirm.
- Q-D: S4a unsafe: daemon_posix keeps one `AssertSend` (+1) for the watch closure, as the closure touches main-thread
  state through `DaemonRt` (Cell/RefCell). Accept (net -12 for S4a), or keep the S2 form (evcompat `event_new` with
  the C callback, no change in S4a for daemon_posix.rs)?

## Appendix A. S0 golden delta for the COORD (worker 100-S0 writes S0 per r1 sec. 3.2)

| id | r2 status | what the S0 worker changes |
|---|---|---|
| L1, L2, L3, L4, L8 | unchanged | nothing |
| L9 | unchanged (body), recorded as a move | add the move note (old path link.rs:25-52) to the S0 record |
| L5 | changed | rewrite to sec. 3.2 text (activations, no further dispatch); mutation event.c:2076-2081 |
| L6 | changed | mutation event.c:3030-3031 (was session_thread.rs:374) |
| L7 | changed | add the zero-tv once and the `what == EV_TIMEOUT` assertion; mutation event.c:2096 |
| L10 | changed | mutation event.c:2789 (was session_thread.rs:374) |
| L5b, L11, L12 | new | write and run with their mutations |
| F1a, F1b, F1c, F1d | new | write (adapter `watch_read` as port02c) and run with their mutations |
| T1, T3, T4, T5, T7 | unchanged | nothing |
| T2 | changed | mutation session_thread.rs:577 -> `event_base_once(.., 1 ms)` |
| T6 | changed | mutation event.c:2752-2755 (was session_thread.rs:374) |
| T8 | changed | the late-loop procedure (helper posts a 30 ms blocking closure 5 ms before each deadline) and the bound 1000 + 60 x k |
| T9 | changed | mutation event.c:3594 (was session_thread.rs:374) |
| T11 | new | write (10 000 rounds) and run with event.c:2752-2755 |
| T10 | new, not S0 | none (S4c) |
| R1-R15 | new | tests/rw31f_migrated.rs `mod regress` (sec. 3.3) |
| link: evbuffer_round_trip, evhttp_new_succeeds | new | tests/rw31f_migrated.rs `mod link` (sec. 3.4) |
| adapters | changed | rw31f_golden.rs `mod lev` adapter gains `watch_read` and `timer_maker`; tests/mod.rs second line is `pub mod rw31f_migrated;` |
| every golden | changed | the "new-loop mutation" column is for S1/S2, not S0 |

Appendix A is kept as written for r2, with three readings fixed by what landed (S0 f56272b1, D-10602): the link tests
are in tests/rw31f_link.rs (done), the adapter is `ev` in tests/rw31f_golden.rs and tests/mod.rs 449-450 hold
`rw31f_golden` and `rw31f_link` (so R1-R15 come in by `#[path]` from rw31f_golden.rs, sec. 3.2), and T8 is the landed
always-readable-socket form (D-10602), not the r2 helper-post form.

## Appendix B. r3 golden delta (review 2), on top of Appendix A

Marked in sec. 3.2 with "r3". Old-code goldens (run on libevent first, as S0) unless stated. Worker 100-S0b
already has L13 (G4) and the L12/T11 mutations (G7); the COORD assigns F1e, F1f, F1g and the L5/L9 record notes. All
old-code rows are written and killed on the old code before S1 starts.
| id | r3 status | what the S0 worker changes | review 2 |
|---|---|---|---|
| L5 | text only | the mutation stays event.c:2076-2081; the expected effect is a hang killed by the watchdog (10 s x k), recorded as such | G7 |
| L9 | record only | the move record lists `on_timer` (link.rs:4-6) beside the body (link.rs:25-52) | G10 |
| L12 | mutation changed | old-code mutation: `on_poll` (timer_ev.rs:889-893) also calls `fire()` after `dispatch_ready`, with `due_by = now + 30 ms` (721) | G7 |
| L13 | new | write and run with the evmap.c:434-436 fd-activation-at-head mutation | G4 |
| F1e | new | write (persistent WRITE and persistent READ variants) and run with the epoll.c:284-285 `EPOLLET` mutation | G3 |
| F1f | new | write and run with the `event_add_nolock_` activate-on-add mutation (event.c:2647-2652) | G4 |
| F1g | new | write and run with the event.c:1647-1650 remove-active-instead-of-del mutation | G5 |
| T8 | none in S0 | landed form kept; the S2 worker records the new-loop mutation reason of sec. 3.2 | G7 |
| T11 | mutation changed | old-code mutation event.c:2759: every second needed notify skipped (file-static counter); T6 keeps 2752-2755 | G7 |
| all r3 rows | new-loop column | for S1/S2 (N:), as for the r2 rows | - |

## Appendix C. r4 golden delta (review 3), on top of Appendices A and B

Marked in sec. 3.2 with "r4". Old-code rows are written and killed on the old code (S0b) before S1 starts; N rows are
run by the S1 worker on the new loop and recorded.
| id | r4 status | what the worker changes | review 3 |
|---|---|---|---|
| F1e | split | F1e-W = r3's WRITE half, unchanged (old-code mutation `EPOLLET` with the write interest, epoll.c:284-285; N: re-MOD for READ only) | H4 |
| F1e-R | new test (r3's READ half on its own) | S0b: write it; old-code mutation `EPOLLET` on the read registration (epoll.c:284-285, `read_change`), expected count 1 instead of 5; S1: N = step 4 removed (also run: step 4 for WRITE only) | H4 |
| F1g | N changed | S1: N = eager disarm AND the `event_add` no-op test on `armed` only (IoWatch `set_armed` rule, timer_ev.rs:846-851); expected kill: `event_pending(B, EV_READ, NULL) != 0`; r3's N (eager disarm alone) recorded as "not killed, by design" | H3 |
| F1h | new | S0b: write it (sec. 3.2 row: A, A2 persistent READ on readable X; pre-run `event_active(C)`, C deletes and re-adds both; pass 1 `EVLOOP_ONCE` runs C only; pass 2 `EVLOOP_ONCE|EVLOOP_NONBLOCK` runs A2 then A); old-code mutation `EPOLLET` on the read registration (epoll.c:284-285): pass 2 runs neither; S1: N = step 4 only after a callback of the fd | H2 |
| rw31f `run` helper | SAFETY text | S0b: reword the SAFETY note of tests/rw31f_loop_cases.rs:126 to the loop-thread contract (sec. 2.1, r4 wording); no code change | H5 |
| S1 unit tests | new | H6 race test (`event_free` vs a collected Ev source, and vs a queued `Activation::Event`); H2 "ready fd with no callback still re-armed"; file tests/rw31f_ev_loop_unit.rs | H2, H6 |
| S4a | new | `SigGuard::new` key-check test (Q-G) | H5 |
