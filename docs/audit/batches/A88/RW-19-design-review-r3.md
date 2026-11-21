# RW-19 design review r3 (A88, worker 88-R3 opus; no code, no build)

Reviewed: `RW-19-design.md` at 89c6aab2 (branch A88-RW19; `git diff b04c6882 HEAD` touches only docs/audit/batches/A88/).
Lines are of `port` b04c6882, `crates/libtransmission/src/` unless named. Checked on the code, against review r2
(1840380a), `target/sched/inflight-{A,B,C}.txt`, `git diff port...B83L` (merge base b04c6882, head c0849c41, read only),
`scripts/ci-inner.sh` and `tools/line-check`.

## Verdict: ACCEPT (with A1 and L1-L5 applied inline by the code worker)

0 BLOCKER, 0 HIGH, 0 MEDIUM, 5 LOW, plus the COORD amendment (A1). Every r2 finding (M1-M3, L1-L5) is resolved on the
code (sec. A). The r3 reshuffles are sound and regress no r1/r2 finding (sec. B). Production unsafe, booked per D-685:
0/-1/-6/+2/+2/0/-1 = **-4** (1238 -> 1234 booked); count-unsafe will read **-6** (1232), because two merges are booked 0
(L3). A1 moves the announcer_udp.rs part out of S2; S2 stays -6 and sound. L1 and L2 are binding: L1 avoids a G0
line-check failure, L2 avoids a deliberate abort (SIGABRT, crash report) on the macOS host during the mutation runs.
Each is fully stated below, so no r4 is needed.

## A. r2 findings

| r2 | status | evidence |
|---|---|---|
| M1 | resolved | Emit sites: wrapper session.rs:2279-2284 (`Blocklists::set_enabled` emits at blocklist.rs:1235), reached from :5508 (setSettings__2, unconditional), :7483 (`tr_blocklistSetEnabled`), rpcimpl.rs:1792 (RPC row) and session_test.rs:382; no other caller (grep). Base M1d (blocklist.rs:1235 removed) leaves all three variants without a record. Site kills: M1c (:7483) only G1a; M1e (:5508) only G1b; M1f (wrapper, after S3 reached only from rpcimpl.rs:1792 and session_test.rs:382) only G1c; M1g (rpcimpl row at S6) only G1c. "Exactly one record" holds: tr_sessionSet emits once via :5508 (no other `changed_` emit in setSettings/alt/rpc load); RPC `sessionSet` (rpcimpl.rs:2097-2111) runs the row once, then rpcNotify. The fixture is buildable: `observe_changes` is pub (blocklist.rs:119), `contains` gated by `is_enabled_` (:1072), `blocklist_enabled()` reads settings (session.rs:2291-2293). |
| M2 | resolved | Bodies stated in S4 (MOVING store first, then today's :5397-5411 block; C-API order :5418-5426 kept). G5b traced, no deadlock: off-thread `run` = `queue` (session_thread.rs:586-597); `queue` holds only the statement-scoped `work_queue_` mutex plus `event_active` (:568-578); `on_work_available` swaps the queue and runs the tasks with no lock held (:690-707); `set_location` takes no lock (torrent.rs:5385-5411). The hold task is queued before the call, so FIFO puts the move after it: the MOVING read is deterministic, M5b/M5c read -1. No flake. Host crash: see L2 (binding). |
| M3 | resolved | initImpl's only caller is session.rs:4928; after `setSettings` (:5245) only `tr_utp_init(self as *mut ..)` (:5249) follows; `session` there is `session_p.get()` of the Box::into_raw pointer (:4908, :4920-4925); `session_lock()` owns an Arc clone (:2026-2030); `tr_utp_init` is `unsafe fn(*mut tr_session)` (tr_utp.rs:339), so the call joins the caller's existing block. Head + caller split is correct, `done` is still sent after the guard drops. Its `//|` lines: L1. |
| L1 | resolved | Stop today 6 keywords (tr_torrentStop :4580, :4590; stop_ptr :4596 fn, :4601, :4603, :4610); after S4 5; booked 0. |
| L2 | resolved | A block-local `fn tr_isTorrent(*const tr_torrent)` shadows the module fn (torrent.rs:3040) inside the C-API body; `tr_return_if_fail!` stringifies the call-site tokens (:3224-3228), log text unchanged; `tr_isTorrent_ptr` is a safe fn (:3049), so the shadow adds no unsafe. |
| L3 | resolved | Observer after load (load emits, blocklist.rs:1250); G2 records `is_active`, M2c pins `settings_ = settings` before `set_active__2` (session_alt_speeds.rs:552-561). |
| L4 | resolved | rw18_regress.rs in the S0, S3, S4 and S6 lists (sec. 6). |
| L5 | resolved | Item 32 ranked first in sec. 5 and in R2's Add text, decision-returning option named. |

## B. r3 reshuffles and r1/r2 regression check
- Goldens in tests/rw18_regress.rs: sound. The file has the session fixture (`start`/`edited`/`apply`/`stop`, :52-109,
  `apply_forced` shows the session-thread pattern with the assert on the test thread). No tests/mod.rs line is needed
  (B83 adds 4 lines after :414). The `rw19` filter selects only the new tests. No other track holds the file.
- S1 keeping `tr_session__peer_mgr_unique_ptr { pub ptr_ }`: sound and smaller. Readers are exactly peer_mgr.rs:3966,
  torrent.rs:4197, session.rs:6753, :8330, :8388, :8409 and the nine test lines named (grep); bug86_regress.rs:261
  (B83L :263) compiles unchanged. Teardown is the same statement (:6753 assignment drops the old owner). `addTorrent`
  is already `pub unsafe fn` (session.rs:8400), so the raw receiver adds no keyword; `addIncoming` (:8386 `pub fn`) +1;
  tr_peerMgrFree fn + block (peer_mgr.rs:4021, :4024) -2, its only caller the Drop (session.rs:3667; grep crates,
  tools). S1 -1 confirmed.
- No r1/r2 regression: C3 provenance (root pointers) now also holds for the utp user data; H2 `addr_of_mut!` unchanged;
  by-id helpers unchanged; item 32 still LEFT with the ranked home; RW-17 getters unchanged (S2 -6: three
  `pub unsafe fn(*const tr_session)` with one block each, :5905, :6540, :7162; Δt -1 at test_fixtures.rs:855).

## C. COORD amendment (binding, OWNER)

### A1. announcer_udp.rs leaves S2
announcer_udp*.rs count as held by track B, so S2 may not edit announcer_udp.rs (impl :1754-1758, doc :1744-1745).
Required change:
- S2 removes only the session.rs field and its three sites (:3682, :8298, :8324-8325). `create(Box::new(
  tr_session__AnnouncerUdpMediator::new(this)) as Box<dyn tr_announcer_udp__Mediator>)` is served by the Box impl
  (announcer_udp.rs:1749), so S2 compiles with announcer_udp.rs untouched. The `&mut tr_session__AnnouncerUdpMediator`
  impl (:1754) stays, dead: trait impls draw no dead_code lint (and lib.rs:5 allows it); it uses the pub `session_`
  field, which stays.
- New late stage **S7** (or folded into S6 if track B has released announcer_udp*.rs by then): announcer_udp.rs :1754-1758
  removed, doc text :1744-1745 reworded, DEVIATIONS announcer_udp.502 note moved here from S2 (session.581 stays S2).
  Δp 0, Δt 0; tests: the announcer_udp_test filter (file not edited). S7 waits for the release; nothing else waits on it.
- Effect on S2: unsafe unchanged (**Δp -6, Δt -1**; the impl holds no unsafe). Soundness unchanged: the stored-pointer
  and field change is entirely in session.rs; the dead impl only builds a Box from a raw pointer and is unreachable.
  The doc line at :1744 is stale between S2 and S7 (no behaviour).
- Note text to change: C6 ("its dead impl goes with S2" -> S7), sec. 2 item 11 stage "2" -> "2, 7", S2 bullet, budget
  table (S7 row 0/0, total unchanged -4), sec. 6 (below), sec. 6b S2 row, records line (announcer_udp.502 -> S7).
- Sec. 6 lines after A1 (paste form):
```
A88-RW19 S2: session.rs tests/session_test.rs tests/test_fixtures.rs
A88-RW19 S7 (after track B releases announcer_udp*.rs; may fold into S6): announcer_udp.rs
A88-RW19 NOT: rpc_server.rs api_compat.rs announcer.rs transmission.rs announcer_udp.rs(until S7) tests/announcer_udp_test.rs tests/mod.rs tests/bug86_regress.rs tests/rpc_test.rs tests/announcer_test.rs tests/rw20b_regress.rs tests/peer_mgr_wishlist_test.rs crates/daemon/*
```
  and drop announcer_udp.rs from the "Union S0-S5" line.

## LOW (the code worker applies these inline; L1 and L2 are binding)

### L1 (binding). Original `//|` lines stay where they are; the note tells the worker to move them in two places
`tools/line-check` (G0 step [e], scripts/ci-inner.sh:27-47) requires the `//|` lines of each `//@ upstream:` section
to match upstream in order. Two instructions break it:
- S1: "`//| delete manager;` `drop(Box::from_raw(self.ptr_))`" in the Drop at session.rs:3663. That Drop lies in the
  session.h section (session.rs:10-3742); a peer-mgr.cc line there is an extra line, and its removal from peer_mgr.rs
  (:4017-4027, peer-mgr.cc section from :1298) is a missing line. Required: tr_peerMgrFree's `//|` lines stay at
  peer_mgr.rs:4017-4027 with a `// [deviation: ...]` pointer to the Drop; the Drop gets a plain comment, no `//|`.
- S3: "The `//|` lines of initImpl after `setSettings(settings, true);` move to the caller with the call". tr_sessionInit
  (:4900-4935) precedes initImpl (:5205) in both files, so the moved lines would be out of order. Required: every
  initImpl `//|` line (including `setSettings(settings, true);` and `tr_utp_init(this);`) stays in `initImpl_head`'s body
  at its position, with a deviation pointer to the caller at :4928.
- Same rule for S3 `emit_changed` (define it right after `set_enabled_quiet`, so `//| changed_.emit();` keeps its
  place before `//| void Blocklists::load`), S4/S6 (the raw `tr_torrentStop`/`tr_torrentSetLocation`/`tr_torrentVerify`
  sit where today's fns are; stop_ptr and the helpers have no `//|`), and S1 tr_session::addTorrent/addIncoming.

### L2 (binding). No assertion or `unwrap` may run on the session thread in any golden
`on_work_available_static` is an `unsafe extern "C" fn` called by libevent (session_thread.rs:681-683) and nothing
catches a panic (no `catch_unwind` in session_thread.rs, session.rs, torrent.rs): a panic in a session-thread task
unwinds into `extern "C"` and aborts the test binary (SIGABRT). The mutation runs exist to make goldens fail, so every
failing check placed inside a `run_in_session_thread` closure is a deliberate crash on the macOS host (RULEBOOK-OPS
"Safety", D-19004). Required, stated in the S0 bullet:
- G4, G5, G6, G1a (if run on the session thread), G2: the closure or observer only records (state, flags, values) into
  a channel or Mutex; every `assert`/`EXPECT_*` runs on the test thread after the wait, as `apply_forced` does
  (rw18_regress.rs:83-101).
- G5b: the hold task body is `let _ = rx.recv_timeout(Duration::from_secs(30));` (no `unwrap`); the test thread reads the
  state into a local, sends the release, waits for DONE in a bounded poll, and only then asserts. A failed assert
  before the release drops the `Sender`, which also ends the hold.

### L3. Budget: booked vs measured
D-685 booking is right (merges booked 0), but count-unsafe will show S3 **+1** (initImpl's utp block :5249 merged into
the caller's block) and S4 **+1** (the second `stop_now` closure block deduplicated), so production reads **1232**, not
1234, after S6. The "production after" column is booked. Each stage note records both figures (booked, measured); the
stop rule (measured above the row by more than +1) is unaffected.

### L4. S6 text slips
- `sess_set!` has **12** rows, not 11: rpcimpl.rs:1739, 1746, 1753, 1759, 1766, 1807, 1823, 1889, 1910, 1922, 1928,
  2045. Name them.
- `tr_blocklistGetRuleCount(session_ref(src))` does not compile: in a getter row `src` is already `&tr_session`
  (rpcimpl.rs:1710) and `session_ref` takes `*mut tr_session` (:343). Write `tr_blocklistGetRuleCount(src)`.
- The setter-type change touches every `set |tgt, ..|` body: 47 rows in :1728-2050 plus the script rows at :2053ff;
  the about 35 non-`sess_set!` rows each become `session_mut(tgt).<method>(..)` (0 unsafe: `session_mut` is a safe
  bridge, :349). Say so, so the S6 diff size is expected.

### L5. `initImpl_head(&mut self)` stays live across the blocklist load emit (pre-existing; record it)
The head keeps today's `blocklists_.load(..)` (:5236-5237), which emits `changed_` (blocklist.rs:1250). The peer manager
is created in `tr_session::new` (:8330) before init and observes that signal (peer_mgr.rs:3696); `on_blocklists_changed`
reads `(*self.torrents_)` (:3809), a session field, through the stored pointer while initImpl's `&mut self` is protected.
Same as today: not a regression, and the table is empty at init. The note does not list it. Add it as LEFT item 35
(home RW-19b, with the H-class rests) in the S3 note and in R2's Add text; no budget change.

## D. Other checks
- Unsafe per stage (check 4), on the code: S0 0; S1 -1 (sec. B); S2 -6 (sec. B; A1 keeps it); S3 +2 (setSettings
  `pub fn` :5287 -> `unsafe fn` +1, its block kept; alt `load` `pub fn` :552 -> `unsafe fn` +1, its block kept; utp block
  merged, booked 0); S4 +2 (SetLocation is a safe `pub fn` today, :5416: fn +1, session/id block +1; Stop 6 -> 5 booked
  0); S5 0 (`as_mut` -> `as_ref` in place); S6 -1 (R1b fn + block -2 at :7452; `sess_get!` one `@call` block -1, its only
  user :1796; raw Verify fn +1 and block +1, today's two blocks moved into `verify_by_id`). Sum **-4** booked. Every new
  caller block is counted: S1/S4/S6 production callers are in existing blocks or call the safe by-id helpers.
- Sec. 6 completeness (check 5): test callers match grep: tr_torrentStop rw15e:252, :327, rw27:408, c37:205;
  SetLocation move_test:363, torrents_test:143; Verify tb17:148, rw27:490, :570, test_fixtures:1006, torrents_test:248;
  getters session_test:256, :267, :1066, :1117, test_fixtures:855; GetRuleCount blocklist_test (8 sites);
  addIncoming rw15b:138, rw15c:201, rw15f:167, :169; `setSettings` rw18:95 only; `alt_speeds_.load` no test caller; no
  caller in crates/daemon, crates/utils or tools. S5's `create(&self)` leaves `let mut` makers in tests (timer_test,
  port02c_timer_regress, bug83_regress, announcer_udp_test:797) as `unused_mut`, which lib.rs:8 allows: no edit, so
  announcer_udp_test.rs stays out of S5. daemon.rs:825 still passes `&mut timer_maker`.
- Sec. 6b (check 5): `git diff port...B83L` code files are exactly rpcimpl.rs, rpc_server.rs, api_compat.rs,
  announcer.rs, transmission.rs, tests/announcer_test.rs, bug86_regress.rs, mod.rs, rpc_test.rs, rw20b_regress.rs and the
  four new rs06/rs07b tests; hunk lines as the note gives them. No added B83 line calls a changed API (grep). B83L's
  rpcimpl.rs keeps `tr_torrentVerify(torrent_mut(tor))` (:509), `.set_location(..)` (:1248), the blocklist row (:1845)
  and `sess_get!` (:1849): S6's targets exist post-B83 at about +50 lines. inflight-B lists no RW-19 S0-S5 file;
  inflight-C (C87) holds crates/daemon only.
- Executability (check 6): with A1 and L1-L4 applied, each stage is executable from the note: files, lines, bodies,
  callers, test edits, mutations and expected counts are given.

## E. For the COORD
- Code may start at S0 after A1 and L1-L5 are applied to the note or handed to the code worker with this file.
- S6 after B83 lands (unchanged); S7 when track B releases announcer_udp*.rs.
- Rulings R1-R4 of the note unchanged; L5 adds item 35 to R2.
