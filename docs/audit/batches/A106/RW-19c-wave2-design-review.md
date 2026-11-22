# RW-19c wave 2 design review (A106, reviewer 106-RD19 opus, read only)

Reviewed: docs/audit/batches/A106/RW-19c-wave2-design.md (A106-D19 90a564fd) against code at 15212a09 (same tree),
r2 docs/audit/batches/B101/RW-19c-design.md, D-10704 Q1-Q8, D-19045/D-19050, D-685, D-695. Every claim below was
re-derived from the code; line numbers are 15212a09.

## Verdict: ACCEPT WITH CHANGES

Two must-fix items in the mutation table, four should-fix items. The S4/S5/R/U designs are sound, keep upstream's
function structure and order of effects, and take the lowest count among the sound forms (D-19050).

## Must-fix
- MF-1 (MW5b line): tr_lpd.rs:1096 is `impl tr_lpd_impl {`. The `if !self.mediator().allowsLPD() {` of announceUpkeep
  is at **1100**. The same text also appears at 988, so the line number matters. Fix the line in sec. 1.3 to 1100. Also
  fix the "readers 1078, 1096, 1098-1198" in sec. 3.1: the readers are 919, 938, 988, 1078, 1100, 1107, 1164, 1167,
  1198 and 1263.
- MF-2 (MW3 hang): with `now()` returning 0, the drop in `Drop for tr_web` calls `startShutdown(0)`, which stores the
  deadline 0. A stored 0 means "no deadline", so the curl worker never leaves its idle wait and `join` blocks forever. The
  test does not merely "take 15 s". Fix: sec. 1.3 states that MW3 runs in the container under an outer `timeout`
  (for example 120 s) and that exit 124 counts as killed, with the log.

## Should-fix
- SF-1 (S4 forwarders): every method of `tr_web__Mediator` has a trait default, so a forwarder that is missing
  from `tr_session__WebMediatorSend` still compiles and falls back to the default without warning. Seven of the eight
  forwarders are pinned by a test:
  - cookieFile, userAgent and proxyUrl: G9
  - bind_address_V4: W4
  - clamp: W1 and W2
  - now: bug54
  - run: G8

  No test pins `bind_address_V6`. With `ip_protocol` Any it is used only when V4 is unset (web.rs:258-260). Fix: sec.
  2.2 lists the eight forwarders by name as a review checklist item, and the unit record states that V6 is pinned by
  review only. An alternative is a W4b test (`bind_address_ipv6 = "::1"`, a V6 fetch), runtime-skipped when the
  container has no IPv6 loopback.
- SF-2 (Sync contract, sec. 2.3): the contract text says "sound concurrently with the session thread's reads". That
  holds only while no whole-session `&mut tr_session` exists without the session lock. It does not hold today:
  - session.rs has 39 `session: &mut tr_session` API functions, for example tr_sessionLimitSpeed at 5935.
  - Other files have 9 more.
  - Tests call these functions from the test thread without the lock.

  Fix: the contract text names this condition and points to the Q-W3 unit as the open item. The old MediatorRef claim
  at web.rs:212-216 had the same hidden condition, so the problem is pre-existing.
- SF-3 (R SAFETY text): the `session_mut` comment at rpcimpl.rs:331-333 says "(session thread)". rpc_test.rs:127,
  rs06_rpcimpl_golden.rs:18 and the planned H4 call `tr_rpc_request_exec__2` from the test thread. The new text should
  claim only the lock argument, and it must not claim that clamp is the only concurrent reader: the session thread's
  unlocked work is another, as in upstream. Production callers are only rpc_server.rs:1575, which runs on the session
  thread.
- SF-4 (S5 stale SAFETY): tr_lpd.rs:559 says "the mediator outlives this object as in upstream". After S5 the object
  owns the mediator. Fix: reword the line and add 559 to the D-647 lines in sec. 7.
- Nit: in sec. 1.4, W2 needs no torrent, so it has 1 unsafe block (`tr_sessionFetch`), not 2. The total becomes +13,
  which is still inside +12..+20.

## Checks done (all hold unless noted above)
1. **S4**
   - Thread crossing:
     - The curl thread reaches `now` (web.rs:294), `clamp` (338) and `run` (561).
     - `fetch` reads proxyUrl and the bind addresses on the fetching thread (745-746).
     - `create` reads cookieFile and userAgent on the constructing thread (729-730).
     - `clamp` takes the registry mutex (session.rs:1666-1675), then does the field-place read of `torrents_` (4040).
     - `run` goes to `SessionLoops::run` by address (1604-1607).
   - Drop order:
     - The Box lives in `Arc<Shared>`. The only clones are the curl thread's (735) and the pooled easy handles (461, owned by the worker).
     - So the mediator drops after `join` (web.rs:802-810), on the thread that drops `web_`.
     - Fields drop in declaration order: `web_` (3327) drops before `torrents_` (3331), `session_mutex_` (3347) and `session_thread_` (3370). `session_thread_`'s destructor removes the registry entry (session_thread.rs:468). The contract text is therefore correct.
   - The wrapper's drop is trivial, a raw pointer.
   - Unsafe count:
     - web.rs: -4 (214, 216, 220, 733).
     - session.rs: +2 (the Send and Sync impls).
     - Measured -2; booked as -2 (two real removals, plus the impls as a move that counts 0, as D-685 requires).
   - Test lines: the edits are setup only. web_test 14, bug40 6, bug54 2, uns06b 2, show.rs 639/641.
     - No assertion line changes.
     - The 15 `rw09_create(&mut med)` lines stay byte-identical.
     - `Med` with `Arc` fields keeps the struct-update literals (339, 438, 550, 569) and the readers (356-358, 448, 450) compiling.
     - The `mediator` is not used after `create` in any of these files.
2. **S5**
   - The inner Box is moved in before `Box::into_raw` (tr_lpd.rs:546) and never moved after.
   - The timers hold only `event_base_` (timer_ev.rs:59-61, 468-471), never the mediator or its maker.
   - The drop order stays as today: the mediator drops before the timers (field 3 against fields 9-10). Today it is freed at the end of the body.
   - -3 (631, 645, 650) are real removals.
3. **R**
   - There are 38 uses (counted).
   - All are reachable only through the private `tr_rpc_request_exec_impl` dispatch: getTorrents through getTorrentIds (380) and 405/425/880/1280, the setters through sessionSet (2155), and the dispatch at 2338.
   - Each of these runs synchronously under the guard at 2377, which is held to the end of the call and covers batches (2379).
   - `torrents__2(&self)` exists (session.rs:1634). get/size/get_matching/get_all/get__4/removedSince are `&self` (torrents.rs:64, 164, 182, 206, 373, 474). The 339 and 889 changes are right.
4. **U**: the 9 readers are tr_udp.rs 492, 504, 551, 553, 569, 583, 630, 632 and 732.
   - `new` has one caller, session.rs:5274. It runs under the lock taken at 5093.
   - `sendto` callers are session.rs:297 and tr_utp.rs:218.
   - I spot-checked the riskiest stack, peer_mgr.rs:6444 `top_bandwidth_.allocate` reaching peer io, then utp_write and UTP_SENDTO. `allocate` takes `&self` (bandwidth.rs:994), so the stack holds no inline `&mut`. The trace is sound.
5. **Goldens**: I hand-traced each mutation against its golden.
   - MW1a, MW1b and MW2 are killed through the pause/timeout path (web.rs:338-341).
   - MW4 is killed: with Any, bind_v4 or bind_v6 is used, and V6 "::" is any, which gives None.
   - MW5a is killed. MW5b is killed after MF-1.
   - MR1, MR2 and MR3 are killed by substring.
   - MR4 is killed: `tr_torrentRemove` runs inline on S, so `removedSince` sees the removed id.
   - MW3 is killed after MF-2.
   - The changed behaviour is pinned, except the V6 forwarder (SF-1).
6. **1:1 shape**: the `//|` lines are unchanged.
   - The Rust-only wrapper is marked `[gap: Rust-only]`.
   - show.rs 640 and the tr_lpd `//|` blocks stay.
   - The tests/mod.rs append goes at 462 (the file has 461 lines).

## Answers
- Q-W1: yes. a91_r3_bandwidth_share.rs:152, 153, 154 and 163 read `web_mediator_.clamp`. Removing the field changes
  assertion lines (D-10704 Q3). The 8087 assignment must stay, so the a91 test keeps a live pointer.
- Q-W2: yes, keep the wrapper separate. BUG-95 (A106-D95 sec. 2 rows 6 and 10) uses SessionPtr/SendPtr/LocalCallback for
  loop-thread timers. There is no shared line, only adjacency: session.rs 8088 next to 8100-8104, and tr_lpd.rs 549-559
  next to 562-569.
- Q-W3: yes, as a separate HK unit. Seed it with `grep -n "session: &mut tr_session"`, which gives 39 in session.rs and
  9 elsewhere, plus `&mut *session` sites. SF-2 records the dependency.
- Q-W4: yes. Loopback 127/8 is Linux only, and the tests run in the container.
- Q-W5: yes. If W5's base runs are unstable, drop W5 and record MW5a/b as unmeasured. S5 then rests on G12, lpd_test and
  ASan.

## New finding (for the COORD, not numbered): design sec. 9 is real and reachable
At session.rs:6503, `drop(unsafe { Box::from_raw(session) })` passes the Box by value. Under Stacked Borrows this makes
a protected Unique retag of the whole session. A curl-thread read through the older raw tag before the `web_` join
inside that drop is UB.

When this can happen:
- Only if tr_sessionClose's timeout expires before the web is idle (`timeout_secs` < 10, or tasks that are still
  running).
- Today, `deadline_reached` calls `now` on every curl-loop turn (web.rs:294). It goes through MediatorRef into the
  inline `web_mediator_` field, which is session memory, so every such close hits it.
- After S4 the `now` path no longer touches the session. Only `clamp` on a tagged (webseed) transfer still reads
  `torrents_`.

Under Tree Borrows the `torrents_` bytes are not written before the join, so this is likely not UB there. Miri cannot
run it because of libcurl.

Suggested fix, which keeps the order of effects:
`std::ptr::drop_in_place(session); std::alloc::dealloc(session.cast(), Layout::new::<tr_session>())`.
With this the drop glue forms only per-field `&mut`. The finding is pre-existing and not an S4 must-fix.
