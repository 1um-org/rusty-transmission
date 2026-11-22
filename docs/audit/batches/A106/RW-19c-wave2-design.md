# RW-19c wave 2 design: S4 web owns its mediator, S5 LPD owns its mediator, rpcimpl `session_mut`, tr_udp_core reader trace (A106; worker 106-D19 opus; no code)

Base: cell base 15212a09 (port + RW-31f, C100-R). Every file:line below is on 15212a09 unless marked "r2" (lines of
520bd0f3 in docs/audit/batches/B101/RW-19c-design.md r2). Inputs: PLAN-units-rewrites.md RW-19c entry (197-222), design
r2 (sec. 1.3, 2 S4/S5/S6, 4, 6), RW-19c-S0-note.md, tests/rw19c_regress.rs, handover/coord-101.md "Next / rests",
D-10703..D-10706, D-19045, D-19050, D-19056, C100 RW-31f-unit-record.md sec. 8.

## 0. Verdict
- S4 and S5 are taken as r2 designed them, re-located on 15212a09, with one change in S4: the session field
  `web_mediator_` stays (upstream's `WebMediator web_mediator_{ this }`, session.h:1459) and `tr_web` owns a second
  mediator value with the same session pointer. Reason: A91 landed `tests/a91_r3_bandwidth_share.rs:152-163`, which
  calls `this.session().web_mediator_.clamp(..)` in four `EXPECT_EQ!` lines; removing the field (r2) would change
  assertion lines, which D-10704 Q3 forbids. Keeping the field still removes the hazard r2 named (the web no longer
  borrows the inline field) and leaves 3 fewer session.rs lines changed.
- rpcimpl `session_mut`: all 38 uses run inside `tr_rpc_request_exec`, which holds the session lock for the whole call
  (rpcimpl.rs:2377); the curl thread's only session read (`clamp`, session.rs:4036-4040) takes the same lock first. So no
  use overlaps the curl-thread `&tr_torrents` read: sound. Two uses (339, 889) need only the table and become the const
  overload `session_ref(session).torrents__2()` (as RW-19c S1 did for the announcer); the 36 setter/dispatch uses keep
  `&mut` (their callees are upstream `tr_session*` API functions that write the session), with the lock named in the
  SAFETY texts. Unsafe 0.
- tr_udp_core `session()` (tr_udp.rs:469-472): 9 readers, all on the session thread, all with no session reference
  protected up the stack, none writing inline session memory (sec. 4). Sound; the Q1 open item closes as recorded
  (D-10704 Q1 form). Unsafe 0; SAFETY text of 470 reworded to cite the trace (comment only).
- Unsafe, wave 2: production **-5** (S4 -2, S5 -3; rpcimpl 0, udp 0), booked under D-685 as r2 booked them. RW-19c
  total with wave 1 (-5): **-10**, inside r2's -10..-8. Tests: new file +14 (range +12..+20), existing test files 0.
- Goldens first: new file `tests/rw19c_wave2_regress.rs`, 6 goldens, 11 named mutations on 15212a09 (10 on the new
  goldens, 1 on an existing session-level test), plus the 12 S0 goldens re-run at every stage.
- Behaviour change: none. Same calls in the same order; every change is an ownership, receiver or borrow form.

## 1. Goldens first (stage W0)

### 1.1 File and rules
- New `crates/libtransmission/src/tests/rw19c_wave2_regress.rs`; `tests/mod.rs` one appended line 462
  `pub mod rw19c_wave2_regress;` (rule 10: appended; no existing test file touched).
- Header comment: "RW-19c wave 2 golden tests (A106; not translated from upstream, no line format, no ledger row). They
  pin what the owned web and LPD mediators and the narrowed rpcimpl table reads must keep. Every API runs on a thread
  its contract allows." Rules T1-T3 of r2 sec. 4.0 apply unchanged (session-thread work inside one `rw19c2_on_s`;
  values crossing threads are `Send`, raw pointers as `usize`; each `unsafe` block has its own true `// SAFETY:`).
- `tr_web::create` changes its signature at S4, so no golden calls it; `<dyn tr_lpd>::create(Box<dyn ..>, base)` does
  not change at S5 (only the field inside), so W5 may call it (as G12 does). The rpcimpl goldens go through `tr_rpc_request_exec__2`.
- Helpers (copied, not imported, as S0 did): H1 `rw19c2_on_s` = rw19c_regress.rs:31-47 (1 unsafe); H2 F-B fixture =
  rw19c_regress.rs:49-95 (`rw19c2_free_port`, `rw19c2_fresh_dir`, `rw19c2_settings`, `rw19c2_init`, `rw19c2_close`, 1
  unsafe), each F-B test holds `crate::shim::gtest::global_state_lock()` and restores `tr_logGetLevel()`; H3
  `rw19c2_magnet` = rw19c_regress.rs:97-105 (1 unsafe); H4 `rw19c2_exec(s, json) -> String` = rs06_rpcimpl_golden.rs:15-33
  (no unsafe; called inside an S closure); H5 one-shot HTTP listener on 127.0.0.1:0 on its own thread (accept one
  connection, read to `\r\n\r\n`, reply `HTTP/1.1 200 OK\r\nContent-Length: 8\r\nConnection: close\r\n\r\nrw19c-w2`, send
  the peer address on a channel), as G8's listener.

### 1.2 The goldens
| id | name | stage | fixture, thread | steps | assertion |
|---|---|---|---|---|---|
| W1 | `rw19c_w2_fetch_tagged_with_live_torrent_completes` | S4 (`clamp` on C via the owned mediator) | F-A `TEST_F!(SessionTest, ..)`, zero torrent (NoFiles); fetch on S | H5 listener; one `rw19c2_on_s`: `id = (*tor).id()`; `let mut o = tr_web__FetchOptions::with_closure(url, done, seconds(10)); o.speed_limit_tag = Some(id);` `tr_sessionFetch(s, o)`; done sends `(r.status, r.body.clone())`; test thread `recv_timeout(30 s)` | `== (200, b"rw19c-w2")` (unlimited torrent: `clamp` admits the bytes; a91 line 152 shows `clamp(id, n) == n`) |
| W2 | `rw19c_w2_fetch_tagged_with_unknown_torrent_never_admits_bytes` | S4 (the `None` arm of `clamp`) | F-A, no torrent needed; fetch on S | as W1 with `speed_limit_tag = Some(999_999)`, fetch timeout `seconds(3)` | done arrives within 30 s with `status != 200` and an empty body (every write is paused: `clamp` returns 0 for an unknown tag, session.rs:4043, upstream `tor == nullptr ? 0U`) |
| W4 | `rw19c_w2_fetch_binds_to_session_bind_address_v4` (`#[cfg(target_os = "linux")]`, Q-W4) | S4 (`bind_address_V4` read in `fetch` through the owned mediator) | F-B, `extra`: `TR_KEY_bind_address_ipv4 = "127.0.0.2"`; fetch on S | H5 listener on 127.0.0.1; on S `tr_sessionFetch(s, with_closure("http://127.0.0.1:<p>/w4", done, seconds(10)))`; test thread receives the peer address and the done status | peer ip `== 127.0.0.2` and status `== 200` |
| W5 | `rw19c_w2_lpd_announce_reaches_owned_mediator` | S5 (`mediator()` and `mediator_mut()` on the owned Box) | F-A; on S | mock `Rw19c2LpdMed { s: usize, next: Rc<RefCell<Vec<(Vec<u8>, i64)>>> }`: `bind_address(t)` -> `tr_address::any(t)`, `port` -> 51413, `allowsLPD` -> true, `torrents` -> one `TorrentInfo { info_hash_str: [b'a'; 40], activity: TR_STATUS_DOWNLOAD, allows_lpd: true, announce_after: 0 }`, `timerMaker` -> the session's (SAFETY as G12), `setNextAnnounceTime` pushes, `onPeerFound` -> false. One `rw19c2_on_s`: `lpd = <dyn tr_lpd>::create(Box::new(med), (*s).event_base())`; `now = tr_time()`; `drop(lpd)`; return `(lpd_was_some, next.borrow().clone(), now)` | `lpd_was_some`; `next` non-empty (one entry per family whose send succeeded; IPv4 at least, Q-W5); every entry `== ([b'a'; 40].to_vec(), now + 240)` |
| W7 | `rw19c_w2_rpc_torrent_ids_by_id_hash_and_all` | R (rpcimpl.rs:339) | F-A zero torrent; exec on S | one `rw19c2_on_s`: `id`, `hash = (*tor).info_hash_string()`; `a = rw19c2_exec(s, {"jsonrpc":"2.0","method":"torrent_get","params":{"ids":[id,"<hash>",999999],"format":"table","fields":["id"]},"id":1})`; `b = ` the same without `ids` | `a` contains `"torrents":[["id"],[<id>],[<id>]]` (id then hash, no dedupe, unknown skipped; rpcimpl.509 text); `b` contains `"torrents":[["id"],[<id>]]` |
| W8 | `rw19c_w2_rpc_recently_active_reports_removed_id` | R (rpcimpl.rs:889) | F-A; on S | one `rw19c2_on_s`: `t = rw19c2_magnet(s, M1)`; `id = (*t).id()`; `tr_torrentRemove(t, false, None, null_mut())`; `r = rw19c2_exec(s, {"jsonrpc":"2.0","method":"torrent_get","params":{"ids":"recently_active","fields":["id"]},"id":2})` | `r` contains `"removed":[<id>]` |

Existing coverage named for wave 2 (no edit): S0 G7 (inline done, nested fetch), G8 (`run` on C -> S), G9 (cookie,
user agent, proxy through the web mediator), G11, G12 (LPD free once); `bug54_regress.rs:69-99`
`SessionTest_bug54SessionCloseReturnsAtWebDeadlineWithSilentTracker` (`now` on the closing thread and on C through the
session's web mediator); `rw10_webseed_golden::rw10WebseedFetchesBlocksAndCountsThroughput` (`clamp` on C, r2 4.6);
`a91_r3_bandwidth_share.rs:146-163` (`clamp` follows the table, through the kept field); `rs06_rpcimpl_golden`,
`rpc_test` (setters through `session_mut`); `lpd_test` HelloWorld and the two-LPD tests (onPeerFound through
`mediator_mut`).

### 1.3 Named mutations (lines of 15212a09; each applied alone, its golden run, reverted; logs ci-logs/rw19c2-<id>.log)
| id | golden | file:line | exact edit | expected |
|---|---|---|---|---|
| MW1a | W1 | session.rs:4043 | `Some(tor) => tor.clamp(TR_DOWN, byte_count)` -> `Some(_) => 0` | every write paused, 10 s timeout, status 0: fails |
| MW1b | W1 | session.rs:4040 | `bandwidth_share(torrent_id)` -> `bandwidth_share(torrent_id + 1)` | lookup misses, 0 admitted: fails |
| MW2 | W2 | session.rs:4043 | `None => 0` -> `None => byte_count` | completes 200 with the body: fails |
| MW3 | bug54 session test (existing) | session.rs:4082 | `shim::time_now()` -> `0` | deadline never reached (drop stores 0 = "no deadline"): close hangs or takes 15 s, `took < 12 s` fails |
| MW4 | W4 | session.rs:4000 | `return Some(addr.display_name__2());` -> `return None;` | curl binds nothing, peer 127.0.0.1: fails |
| MW5a | W5 | tr_lpd.rs:1198 | delete the line | `next` empty: fails |
| MW5b | W5 | tr_lpd.rs:1096 | `if !self.mediator().allowsLPD() {` -> `if self.mediator().allowsLPD() {` | upkeep returns at once, `next` empty: fails |
| MR1 | W7 | rpcimpl.rs:346 | `tor = torrents.get(id);` -> `tor = torrents.get(id + 1);` | one row only: fails |
| MR2 | W7 | rpcimpl.rs:355 | `tor = torrents.get__4(val);` -> `tor = std::ptr::null_mut();` | one row only: fails |
| MR3 | W7 | rpcimpl.rs:372 | `torrents_vec = torrents.get_all();` -> `torrents_vec = Vec::new();` | `b` has no row: fails |
| MR4 | W8 | rpcimpl.rs:889 | `removedSince(cutoff)` -> `removedSince(cutoff + 1_000_000)` | `"removed":[]`: fails |

6 goldens, 11 mutations. W0 gate: the 6 goldens pass on 15212a09 + the new file (3 runs, one with
`--test-threads=1`, inside the container via `scripts/dev.sh`), every mutation killed; a survivor stops the worker and
goes to the COORD with its log. MW3 may hang the test process: container only (worker rules 7).

### 1.4 Test unsafe (W0), one block per entry call as S0 measured
H1 1, H2 close 1, H3 1; W1 2 (`id` read, `tr_sessionFetch`); W2 2; W4 1; W5 2 (`event_base`, mock `timerMaker`); W7 2
(`id`, `info_hash_string`); W8 2 (`id`, `tr_torrentRemove`). Total **+14** (range +12..+20; above +20 stops for the
COORD). Production 0.

## 2. S4 web owns its mediator

### 2.1 Prerequisites (met on 15212a09)
A91 R3 landed (`clamp` = `unique_lock` then a field-place `torrents_.bandwidth_share(id)` under the lock,
session.rs:4033-4045); RW-31f S4c landed (`run` -> `run_in_session_thread` -> `SessionLoops::run`, session.rs:1604-1607,
session_thread.rs:860-880, no session deref; `unique_lock` through the registry, session.rs:1666-1675).

### 2.2 Edit list (production)
- web.rs 209-222: `/// The mediator the web object owns (upstream: a reference the caller keeps valid, web.h:176).`
  `struct MediatorRef(Box<dyn tr_web__Mediator + Send + Sync>);` with `impl MediatorRef { fn get(&self) -> &dyn
  tr_web__Mediator { &*self.0 } }`. Gone: `#[derive(Clone, Copy)]` 210, the SAFETY lines 212-213/215/219 and the two
  `unsafe impl` 214, 216 and the deref 220. 277 `mediator: MediatorRef` unchanged; reader lines 294, 338 (A91), 561,
  745, 791 unchanged (`.get()` kept).
- web.rs 701-703: doc reworded "The web object owns its mediator; the mediator must be `Send + Sync` because the curl
  thread calls `now`, `clamp` and `run`." and `pub fn create(mediator: Box<dyn tr_web__Mediator + Send + Sync>) ->
  Box<tr_web> {`. 729-730 text unchanged (they read through the Box, same order). 732-733: the SAFETY line goes;
  `let mediator = MediatorRef(mediator);`.
- session.rs insert at 663 (after the `impl tr_web__Mediator for tr_session__WebMediator` block, 637-662):
  ```
  // [gap: Rust-only] RW-19c S4: the session's web mediator as the value the curl thread shares (upstream passes the
  // field web_mediator_ by reference, session.h:1459-1460); built only by the session constructor (session.rs ~8088)
  struct tr_session__WebMediatorSend(tr_session__WebMediator);
  // SAFETY: <contract, 2.3>
  unsafe impl Send for tr_session__WebMediatorSend {}
  // SAFETY: as above: the curl thread reaches only now, clamp and run through `&self`, each sound concurrently with the session thread's reads
  unsafe impl Sync for tr_session__WebMediatorSend {}
  impl tr_web__Mediator for tr_session__WebMediatorSend { /* the eight methods, each `self.0.<name>(..)` (inherent methods win), no unsafe */ }
  ```
  About 32 lines.
- session.rs 8088: `(*this).web_ = Some(tr_web::create(Box::new(tr_session__WebMediatorSend(tr_session__WebMediator::new(this)))));`
  (inside the existing constructor block, booked 0). 3328 (field), 8060 (placeholder), 8087 (field assignment) stay
  (r2's 3695-3696, 8480, 8507 removals are not taken, sec. 0; DEV row 2.6).
- crates/utils/src/show.rs 639 `let mediator = Mediator;`, 641 `let mut web = tr_web::create(Box::new(mediator));`
  (`Mediator` is a unit struct: `Send + Sync`).

### 2.3 Contract text (once, on the Send impl)
"The wrapper holds the session address. It is built only in the session constructor (session.rs ~8088, after the
session loop registration at 8080) and moved into the session's `tr_web`, which drops it on the thread that drops
`web_` after joining the curl thread (`Drop for tr_web`, web.rs:802-810; `web_` is declared before `torrents_`,
`session_mutex_` and `session_thread_`, session.rs:3327/3331/3347/3370, so the join precedes their drop and the registry
entry's removal). The curl thread calls only `now` (no session access), `clamp` (A91 R3: takes the session lock through
the registry, then reads only the `torrents_` table by field place; the table's writers hold the same lock,
session.rs:4033-4045) and `run` (posts through `SessionLoops` by address, no session memory, session.rs:1604-1607).
`cookieFile`/`userAgent` run in `tr_web::create` on the constructing thread; `proxyUrl`/`bind_address_*` in
`tr_web::fetch` on the fetching thread (DEV web.611), the session thread by `tr_sessionFetch`'s contract. The registry
holds the session's entry for the curl thread's whole life, so `unique_lock` never takes its field fallback there."

### 2.4 Edit list (tests; reason for every line: "`create` takes the owned mediator"; no assertion line changes)
| file:line | edit |
|---|---|
| web_test.rs:128, 155, 184 | `let mut mediator = tr_web__Mediator__Default;` -> `let mediator = ..` (comment kept) |
| web_test.rs:135, 162, 187 | `tr_web::create(&mut mediator)` -> `tr_web::create(Box::new(mediator))` (`[deviation: web_test.002]` markers 134/161/186 stay) |
| web_test.rs insert above 204 | `#[derive(Clone, Copy)]` (135 and 162 box a copy in each loop turn) |
| web_test.rs:221-222 | `fn rw09_create(m: &mut Med) -> Box<tr_web> {` / `tr_web::create(Box::new(m.clone()))` |
| web_test.rs:228 | `#[derive(Default)]` -> `#[derive(Clone, Default)]` |
| web_test.rs:233-236 | `clamp_calls: Arc<AtomicUsize>`, `proxy_threads`, `clamp_threads`, `run_threads`: `Arc<Mutex<Vec<ThreadId>>>` (the web's clone shares what 356-358, 448, 450 read; their text unchanged through deref) |
| bug40_regress.rs:13, 56, 95 | `let mut mediator = M;` -> `let mediator = M;` |
| bug40_regress.rs:14, 57, 96 | `tr_web::create(&mut mediator)` -> `tr_web::create(Box::new(mediator))` |
| bug54_regress.rs:27, 28 | the same two edits |
| uns06b_regress.rs:140, 141 | the same two edits (`Box<tr_web>` annotation stays) |
24 test lines (web_test 14, bug40 6, bug54 2, uns06b 2) + show.rs 2, as D-10704 Q3 granted. The 15 rw09 creation lines
(340 ... 635) and their `let mut med` lines stay byte-identical. a91_r3_bandwidth_share.rs: no line.

### 2.5 Order of effects, soundness, unsafe
- Order: web.cc `create` reads cookieFile and userAgent, then spawns the curl thread: same; upstream's session passes
  its field; ours passes a value with the same pointer (no state besides the pointer, session.rs:633-636).
- Soundness: the curl thread no longer holds a lifetime-erased borrow of the inline field (r2 sec. 1.3 hazard gone; a
  whole-session retag can no longer invalidate the mediator's tag); `Send + Sync` is now checked by the compiler at every
  `create` caller and claimed once, on a private type.
- Unsafe: production measured -2 (web.rs -4: 214, 216, 220, 733; session.rs +2: the wrapper impls); booked -2 under
  D-685 (the impls are a move, the deref and the transmute are removals). Tests 0. utils 0.
- Gate (stage): rw19c_regress (12), rw19c_wave2_regress W1/W2/W4, web_test, bug40, bug54, uns06b, a91_r3_bandwidth_share,
  rw10_webseed_golden; `cargo build -p utils` (show.rs). Miri: none (libcurl); full ASan in the cell gate.

### 2.6 Records (S4)
- DEV new web.613 (next free at writing; COORD confirms): `create` takes `Box<dyn tr_web__Mediator + Send + Sync>` and
  owns it (web.h:176 `create(Mediator&)`).
- DEV new session.617: private `tr_session__WebMediatorSend` (Send/Sync contract once); the field `web_mediator_` is
  kept (upstream's) and `tr_web` owns a second value with the same session pointer.
- DEV new show.190: `create(Box::new(mediator))` (show.cc `tr_web::create(mediator)`).
- DEV web_test.002 reworded (owned mediator, a boxed copy per loop turn).
- No DEV for bug40/bug54/uns06b (not translated). Unit record lists the 24 + 2 lines with the reason (Q3).

### 2.7 Thread crossing vs BUG-95 and A91
- BUG-95 (timer `Send` bound, parallel design A106-D95): the web mediator makes no timer, `run` already requires
  `Send` (`SessionLoops::run` takes a `Send` callback; the `AssertSend` payload at session.rs:4066-4070 is unchanged and
  not S4's line). No line overlap in web.rs. In session.rs BUG-95's constructor timer closures (8099-8104) neighbour S4's
  8088 (second lander rebases, D-647 pattern). The S4 wrapper must not be merged into a BUG-95 "loop-thread" wrapper:
  its contract is the curl thread's, not the loop thread's (Q-W2).
- A91's clamp form is cited, not changed: S4 edits none of session.rs 4033-4045 or web.rs 330-345.
- RS-05 rest 1 (non-`Option` subsystems, same cell): touches 8061 and 8088 (`Some(..)`) and the `web_` readers 2753,
  6377, 6424: one shared line (8088); S4 first, RS-05 rest 1 rebases (or the reverse; one line).

### 2.8 Risks
- R-S4-1: the `Clone` of `Med` in rw09 shares counters only through the four `Arc` fields; a field added later without
  `Arc` would split between the test's and the web's copy. Mitigation: the rw09 tests that read state (356-358, 448,
  450) run in the stage gate.
- R-S4-2: W4 needs 127.0.0.2 routable (Linux loopback /8); the macOS host is excluded by cfg (Q-W4).

## 3. S5 LPD owns its mediator

### 3.1 Edit list (tr_lpd.rs; C100's reserved lines 545-551, 627-651, 1352 re-located: 550, 628-631, 641-651, 1349)
- 1349: `mediator_: Box<dyn tr_lpd__Mediator>,`.
- 549-550: `mediator_: mediator,` (the `[deviation: tr_lpd.013] [deviation: tr_lpd.204]` comment 549 reworded: "the
  object owns its mediator; the Box is dropped with the object").
- 628-631: the `[deviation: tr_lpd.204]` marker stays on a reworded comment ("the mediator Box is dropped by field drop
  right after this body, as upstream's reference outlives nothing here"); the SAFETY line 630 and the free 631 go.
- 641-651: `fn mediator(&self) -> &dyn tr_lpd__Mediator { &*self.mediator_ }` and `fn mediator_mut(&mut self) -> &mut dyn
  tr_lpd__Mediator { &mut *self.mediator_ }`; SAFETY lines 644, 649 go; the comment 642 reworded (DEV tr_lpd.200 kept).
- Unchanged: the constructor block 558-584 (`(*this_ptr).mediator()` calls), readers 1078, 1096, 1098-1198.

### 3.2 Order, soundness, unsafe
- Order: today the mediator is freed at the end of the Drop body (after the events are reset and the sockets closed);
  after S5 it is dropped by field drop right after the body, before `mcast_sockets_` (plain), `events_` (already None)
  and the two timers. The timers own no mediator state (they hold `this_ptr` closures, 562-569), so no field drop reads
  the mediator; drop count stays one (G12, MW-none: G12's M12 now has no line to delete; G12 still pins "once").
- Soundness: the object is reached through its root (`Box::into_raw`, 546) only; the inner Box is moved into place
  before the root is leaked and never moved after, so no retag of the mediator follows `new_raw`. `mediator_mut`'s
  `&mut` is a child of the caller's `&mut self`.
- Unsafe: production -3 (631, 645, 650), booked -3 (real removals: ownership replaces the raw pointer). Tests 0
  (lpd_test, G11, G12 unchanged).
- Gate (stage): rw19c_regress (12), W5, lpd_test. Miri: not runnable (multicast sockets; r2's "Miri on lpd ownership"
  is not possible); ASan G12 + W5 in the cell gate cover the free.

### 3.3 Records (S5)
DEV tr_lpd.204 reworded (Box field, dropped by field drop); tr_lpd.200 reworded (safe accessors over the owned Box);
tr_lpd.202 unchanged (the root handle).

### 3.4 Overlaps and risks
- BUG-95: the two timer closures at 562-569 capture `this_ptr` (`!Send`) and are BUG-95 callers; S5's lines are 549-550,
  628-631, 641-651, 1349: disjoint, adjacent (second lander rebases).
- R-S5-1: field drop order is now part of the behaviour (mediator before timers). A future field reorder that puts
  `mediator_` after the timers changes nothing observable today but should keep the mediator first; noted in the
  tr_lpd.204 text.

## 4. tr_udp_core `session()` reader trace (Q1 open item; D-10704)
`tr_session__tr_udp_core::session()` (tr_udp.rs:469-472) forms a shared `&tr_session` for one call. Readers:

| reader | callee and what it touches | caller chain and thread | borrow / lock up the stack | writes inline session memory? |
|---|---|---|---|---|
| tr_udp.rs:492, 569 `has_ip_protocol` | `ip_cache_` (Rc heap) `state()` read, session.rs:2615-2618, ip_cache.rs:155-158 | `new` <- session.rs:5274 `setSettings__2` <- `setSettings` (session.rs:4963, asserts S at 4968) from initImpl's session-thread closure (4580) and `set_in_session_thread` (5600-5618) | raw receivers only (`setSettings__2(this: *mut ..)`, 5091; the RHS at 5274 is evaluated before the place write); session lock held (5093) | no |
| 504, 583 `bind_address` | `ip_cache_.bind_addr` -> IPCacheMediator `settings_bind_addr` (shared read of `settings_.bind_address_ipv4/6`, session.rs:794-805); for IPv6 also `source_address` (ip cache state) | as above | as above | no |
| 551, 630 `setSocketDiffServ` | reads `settings_.peer_socket_diffserv`, `setsockopt` on the new socket (session.rs:1999-2002) | as above | as above | no |
| 553, 632 `allowsUTP` | `session_lock()` (Arc clone: refcount in the Arc's heap, recursive, already held), reads `settings_.utp_enabled` (session.rs:6817-6825) | as above | as above | no |
| 732 `source_address` in `sendto` | ip cache state read (session.rs:2650-2653) | (a) AnnouncerUdpMediator::sendto (session.rs:293-297) <- tau tracker sends from announcer upkeep (timer, S) and from `handle_message` in `on_readable` (tr_udp.rs:387-391, S); (b) `utp_send_to(&tr_session)` (tr_utp.rs:216-219) <- libutp UTP_SENDTO callback (tr_utp.rs:260-265) <- `tr_utp_packet` in `on_readable` (397), the uTP timer, peer io writes, all on S | the protected references above are `&mut dyn tr_announcer_udp` / libutp state / peer io objects, all heap objects outside the session struct; the inline-field temporaries (`(*session).announcer_udp_.as_mut().unwrap()`) are not protected past the deref; (b) adds a second shared `&tr_session` (shared-shared) | no |
`on_readable` (tr_udp.rs:329-405) reads the session by field places through its raw argument, not through `session()`;
the watch closure captures the address (`watch_udp_socket`, 63-71, readers 558, 637 pass `this.session_` by value).

Conclusion: **sound**. Every reader runs on the session thread; no `&mut` covering inline session memory is protected
above any reader; no reader or callee writes inline session memory (the ip cache state, the Arc count and the
sockets are outside the session struct); the only off-thread session reader (the curl thread's `clamp`) reads
`torrents_` under the session lock, and the `new` readers run under that lock too (5093), while the `sendto` readers only
read. Record form: D-10704 Q1 ("close as recorded, sound with the trace"). Code: SAFETY text of tr_udp.rs:470 reworded to
"session_ is the live session that owns this object; every reader runs on the session thread with no session `&mut`
above it and only reads (RW-19c wave 2 trace, docs/audit/batches/A106/RW-19c-wave2-design.md sec. 4)" (comment only,
D-647 grant tr_udp.rs:470). Unsafe 0. No golden (no code change; r2 G11 and the RW-31f S4b udp tests run in G0).

## 5. rpcimpl `session_mut` (A91 R3 review N-1)

### 5.1 Where the 38 uses run
| use | lines | enclosing | lock |
|---|---|---|---|
| table read | 339 | `getTorrents` (called by queue_move 405, start_torrents 425, torrentStop 462, torrentRemove 477, torrentReannounce 495, torrentVerify 508, torrentGet 880, torrentSet 1226, torrentSetLocation 1252, torrentRenamePath 1280: all synchronous parts of handlers) | held |
| table read | 889 | `torrentGet` (SyncFn::Notify) | held |
| setters | 1790-2122 (35 rows of `MAP_STORAGE`, session_accessors) | `sessionSet` (2156-2169) only | held |
| dispatch | 2338 | `tr_rpc_request_exec_impl`, SyncFn::Session handlers (freeSpace, groupGet, groupSet, sessionGet, sessionStats) | held |
Every path enters through `tr_rpc_request_exec` (rpcimpl.rs:2372-2383; `tr_rpc_request_exec__2` 2384-2393 calls it;
the server calls `__2` at rpc_server.rs:1575), which takes `unique_lock(session)` at 2377 and keeps the guard to the end
of the call, batch included (2379). No use sits in a done function or callback that runs later (the async handlers'
completions use the raw pointer). The curl thread's `clamp` takes the same registry mutex before its `torrents_` read
(session.rs:4036, 4040). So the whole-session `&mut` and the curl-thread read never overlap in time: **sound** at all 38.

### 5.2 Design (lowest count, upstream structure and order kept)
- 339: `let torrents = session_ref(session).torrents__2();` (upstream rpcimpl.cc getTorrents `session->torrents()`; the
  const overload returns the same table; `get`, `get_matching`, `get__4`, `get_all`, `size` are `&self`,
  torrents.rs:64, 164, 182, 206, 373).
- 889: `let ids = session_ref(session).torrents__2().removedSince(cutoff);` (`removedSince(&self)`, torrents.rs:474).
- 329-333: comment and SAFETY text: "the caller runs inside `tr_rpc_request_exec`, which holds the session lock
  (2377) for the whole call; the only off-session-thread reader of session memory, the web mediator's `clamp`
  (session.rs:4036-4040), takes the same lock first, so it cannot overlap this `&mut`" (comment only).
- 2337: the comment names the same lock (comment only).
- Kept: the 35 setter uses (their callees are the upstream `tr_sessionSet*` and `tr_session` setters, which take the
  session `&mut` and write it: no narrower sound borrow exists without changing upstream function signatures) and
  2338 (the handler table's `fn(&mut tr_session)` shape, upstream `tr_session*`).
- Unsafe: 0 (both helpers exist; no block added or removed). No DEV row (the const overload is upstream's, as RW-19c S1).
- Goldens W7, W8; existing rs06_rpcimpl_golden, rpc_test.
- D-647 lines: rpcimpl.rs 329-333, 339, 889, 2337.

## 6. Stages, commits, booking
| stage | content | production unsafe (D-685 booking) | tests unsafe | DEV rows | gate (worker, own tests) |
|---|---|---|---|---|---|
| W0 | new goldens W1, W2, W4, W5, W7, W8; 11 mutations | 0 | +14 (+12..+20) | none | 6 goldens x3 on 15212a09; mutations killed |
| S4 | sec. 2 | -2 (web.rs -4, session.rs +2 booked as move) | 0 | web.613, session.617, show.190 new; web_test.002 reworded | sec. 2.5 |
| S5 | sec. 3 | -3 | 0 | tr_lpd.204, tr_lpd.200 reworded | sec. 3.2 |
| R | sec. 5 | 0 | 0 | none | rw19c_regress, W7, W8, rs06_rpcimpl_golden, rpc_test |
| U | tr_udp.rs:470 SAFETY text | 0 | 0 | none | none (comment) |
| S6 | records | 0 | 0 | as above | devcheck, count-unsafe |
| wave | | **-5** | **+14** | | cell gate: G0, full ASan, GS, GRPC, GPe |
Each stage its own commit with its measured delta in its note; a stage whose measured production delta exceeds its
row by more than +1 stops for the COORD (r2 rule). The 12 S0 goldens run at every stage.

S6 records: PLAN RW-19c status (wave 2 done; RW-19 items 1, 3 data part, 12 done or closed as recorded; Q1 closes
including tr_udp_core `session_` with sec. 4 and BoundSocket `cb_data_` as r2 recorded); the A91 N-1 item closed sound
with sec. 5.1; unit record with the S4 test-line list (Q3) and per-stage bookings.

## 7. D-647 lines requested (15212a09)
- web.rs 209-222, 701-703, 732-733.
- session.rs insert at 663 (about 32 lines), 8088.
- crates/utils/src/show.rs 639, 641.
- tr_lpd.rs 549-550, 628-631, 641-651, 1349.
- rpcimpl.rs 329-333, 339, 889, 2337.
- tr_udp.rs 470 (comment).
- Tests: new tests/rw19c_wave2_regress.rs, tests/mod.rs append 462; web_test.rs 128, 135, 155, 162, 184, 187, insert
  above 204, 221-222, 228, 233-236; bug40_regress.rs 13-14, 56-57, 95-96; bug54_regress.rs 27-28; uns06b_regress.rs
  140-141 (track B holds these files: their release is the COORD's, rule 10).

## 8. Questions for the OWNER
- Q-W1: keep the session field `web_mediator_` (upstream's; A91's test reads it in 4 assertion lines) and give `tr_web`
  its own mediator value, instead of r2's field removal? Recommendation: yes (no assertion line changes; same unsafe).
- Q-W2: the S4 Send/Sync wrapper stays its own private type with the curl-thread contract, separate from any wrapper
  BUG-95 introduces for loop-thread timer closures? Recommendation: yes; A106-D95 to be told the name so it does not
  reuse or merge it.
- Q-W3: rpcimpl is sound because of the exec lock. Outside rpcimpl, a whole-session `&mut tr_session` formed on the
  session thread without the session lock could overlap the curl thread's `clamp` read of `torrents_` (the same pattern
  BUG-94 R3 removed for torrent bytes). Not traced here (out of scope). Scan it as a separate item (final verification
  DC-05 or a new HK unit)? Recommendation: a HK unit with a grep-based list.
- Q-W4: W4 is `#[cfg(target_os = "linux")]` (127.0.0.2); accept? Recommendation: yes (tests run in the container).
- Q-W5: W5 needs one successful LPD multicast send in the container (as lpd_test's HelloWorld does). If its base runs
  are not stable, drop W5 and keep MW5a/b unmeasured (S5 then relies on G12 and lpd_test)? Recommendation: yes.

## 9. Observation (outside the task; for the COORD, not numbered)
session.rs:6503 `drop(unsafe { Box::from_raw(session) })` in `tr_sessionClose` passes the whole session Box by value
(a Unique retag) while the curl thread may still run `clamp` (reading `torrents_` under the lock) until `web_`'s drop
inside that same call joins it. Theoretical aliasing (Box noalias), pre-existing, unchanged by S4; home for the COORD.
