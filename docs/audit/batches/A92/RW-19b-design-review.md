# RW-19b design review r1 (A92, reviewer 92-DR opus; no code run)

Reviewed: `RW-19b-design.md` r1 (fbf07eb3) against the code at f3c2ce21 (branch A92-RW). Lines are of that base,
`crates/libtransmission/src/` unless named. Scope sources read: PLAN-units-rewrites.md "### RW-19b", A88
`RW-19-design.md` sec. 2/4/5/8, D-19038, D-19043, D-685, B89 `UNS-06b-notes.md` (b32f817f), target/sched/inflight-B.txt.

## Verdict: FIX
The design is careful and its line references check out (every torrent.rs, session.rs, cache.rs, blocklist.rs,
peer_mgr.rs and session_alt_speeds.rs citation spot-checked matches f3c2ce21). The traced hazards for 32, 32c, 35,
35b, 26b, 30, 15, 36 and the C6/C7 constraints are real (sec. 2 below). Item 32's "return the decision" form is sound,
behaviour-neutral and correctly costed at Δp 0 against the seven-`unsafe fn` option (+9 production, about +23 test
blocks: session_alt_speeds_test.rs:223, :251-257, :269-307, :330-349, phase6_regress.rs:35-36, :100-103). Wave-1 file
lists (S0-S4) contain none of web.rs, webseed.rs, rpcimpl.rs, tests/session_test.rs, tests/test_fixtures.rs,
crates/daemon/*, and no wave-1 change forces an edit there (callers grepped: alt mediator impls are only session.rs:260,
session_alt_speeds_test.rs:126, phase6_regress.rs:19, rw18_regress.rs:1147; cache read/flush_file callers only
peer_msgs.rs, inout.rs, session.rs, cache_test.rs; Blocklists::load/update_primary_blocklist callers only session.rs).
The four Miri tests are session-less (boxed alt-speeds with a stub mediator; boxed `Blocklists` on a temp folder;
miri.sh already passes `-Zmiri-disable-isolation`).

Findings: 22. **Blocking wave 1 (S0-S4): 7** (F1-F7). Wave-1 should-fix, not blocking: 6 (F8-F13). Later stages only
(S5-S9, rulings): 9 (F14-F22).

## Findings blocking wave 1

F1 (S2, item 26b; high). cache.rs:213-231, inout.rs:441/:471, session.rs:8064-8065.
What is wrong: the S2 form computes `first`/`last` and calls `tr_ioRead` through `torrent_of(reg, tor_id)`, which
returns `&mut tr_torrent` (cache.rs:58-61). Today a read with nothing to flush forms no torrent `&mut` at all (it uses
the caller's `tor`). After S2 every read forms two `&mut` retags of the torrent. `recalculate_hash(tor: &tr_torrent)`
(inout.rs:441, from `tr_ioTestPiece` :557, i.e. every piece verify and `ensure_piece_is_checked` on the peer path,
peer_msgs.rs:4742) holds a protected `&tr_torrent` on the same torrent across the call, so S2 turns every verify read into
UB (write retag under a protected shared reference), not only reads that overlap cached blocks. Second, S2 does not fix
the `close_torrent_file` path: `close_torrent_file(&mut self, tor: &tr_torrent, ..)` (session.rs:8064) keeps its own
protected `tor` parameter across `flush_file` -> `write_span` -> `torrent_of` (`&mut` of the same torrent); the
"residual" text names only the caller `on_file_completed`, not this nearer protector.
Required change: (a) no torrent `&mut` on the non-flush steps of `read`: either a shared lookup funnel
(`fn torrent_ref_of(reg, id) -> Option<&tr_torrent>`, its own SAFETY block, booked **+1**) used for first/last and
`tr_ioRead`, or a zero-cost split (`flush_for_read(reg, tor_id, first..=last)` only; the callers compute the range and
call `tr_ioRead` with a reference taken after the flush, e.g. a fresh `self.tor_detached()` in peer_msgs.rs). State
which, and re-book S2 (0 or +1). (b) Either `close_torrent_file` takes `tor_id` (caller torrent.rs:7254, in its existing
block) or sec. 3.3 "Residual" names `close_torrent_file`'s own `tor` parameter. (c) Sec. 2 row 26b "UB on every peer
read that overlaps cached blocks" add "and is not served whole from one cached block (cache.rs:216-221)".

F2 (S0 goldens G35a, G35b; high). tests/rw18_regress.rs:684-701 (fixture), blocklist.rs:1252-1259, :1333-1378.
What is wrong: neither golden kills its base mutation. The A88 fixture writes level1 = `10.5.6.7/8`, which contains
`RW19_A` = 10.1.2.3 (rw18_regress.rs:679, :687). G35a turns the blocklist on (each list `setEnabled(true)`, so level1
now contains A) and reloads: under M35a (emit above `blocklists_ = load_folder(..)`) the observer sees the old lists,
which already contain A: record (true, true), same as the base. G35b: `update_primary_blocklist` adds the default
`.bin` beside `level1.bin`, which still contains A, so under M35b (emit above the push) the observer again sees
(true, true). Also turning the blocklist on emits a record of its own that the expected "one record" does not account
for.
Required change: give both tests a pre-state whose lists do NOT contain A: rewrite level1 to a range without A (e.g.
`192.0.2.0/24`), enable, reload, then clear the record buffer; G35a then rewrites level1 to contain A and reloads
(expect exactly [(true, true)]; M35a -> [(true, false)]); G35b sets content with a file containing A from that same
pre-state (M35b -> [(true, false)]). State "records counted from after the clear" in both rows.

F3 (S0 golden G32c; high). session_alt_speeds.rs:618-635 (check_scheduler), :668-685 (set_active__2).
What is wrong: M32e ("`scheduler_set_is_active_to_ = Some(active)` removed") is not killed. `set_active__2` emits only
on a change (`force || tgt != active`), so the second `on_now_timer` with the record never set decides `Some(true)`
again, calls `set_active(true)` on an already-active object and emits nothing: same as the base.
Required change: G32c sequence = forget hook, `on_now_timer` (expect one record (true, false, true)),
`tr_sessionUseAltSpeed(false)` (one user record (false, true, false)), `on_now_timer` again: base expects **no** record
(the user override sticks while the scheduler's record equals its decision); M32e gives a scheduler record
(true, false, true). Keep M32f/M32g on the first call.

F4 (S0, all G32 goldens; medium). session.rs:4964-4975.
What is wrong: the real now timer runs `check_scheduler` every second on the session thread. If a G32 test spreads
its steps over several `rw19_on_session` calls, the timer can apply the schedule between them (after the forget hook,
after UseAltSpeedTime), so a record can come from the timer instead of the call under test, and site mutations at
:4975 also change the timer. Also G32b/G32c are written "after G32a's state"/"after G32b": Rust tests are independent
and run in parallel.
Required change: each G32 test builds its whole state itself and runs all its steps inside ONE session-thread closure
(the timer cannot interleave on the same thread); records are read after that closure returns.

F5 (S0, Miri test `rw19b_miri_alt_mediator_reenters`; medium). session_alt_speeds.rs:671.
What is wrong: the S0 test (written against the base) has the stub call `set_active__2`, which is a private
`unsafe fn` of session_alt_speeds.rs until S1 makes it `pub(crate)`: S0 does not compile.
Required change: either S0 makes `set_active__2` `pub(crate)` (visibility only; S0 already edits
session_alt_speeds.rs for the hook; add it to the S0 inflight line), or the base stub calls `(*owner).set_active(!a,
User)` and S1 changes that call line (list it as a D-697 line of S1).

F6 (S0 golden G26b; medium). cache.rs:213-221.
What is wrong: "a read of an overlapping range at a different offset" is served straight from the cache when the whole
request lies inside cached block 0 (early return), so `flush_range` is never reached and M26a/M26c survive. Reading past
block 0 also needs block 1 on disk, or `tr_ioRead` fails for a reason unrelated to the flush.
Required change: block 1 written through to disk first (or cached and flushed), then block 0 cached with a pattern; the
read spans the boundary (e.g. byte `BlockSize - 8`, length 16). Expected: pattern bytes then block-1 bytes, cache no
longer holds block 0. M26a/M26c: the first 8 bytes are not the pattern.

F7 (sec. 0, sec. 6, R4; medium, text). session.rs.
What is wrong: sec. 0 says "Every stage needs the same-file ruling R4 with B89-U6 on session.rs", sec. 7 says S0-S2
start without rulings. B89-U6 does not touch session.rs: `git diff --stat f3c2ce21 b32f817f` lists announcer_http.rs,
rpc_server.rs, rpcimpl.rs, tests/mod.rs, tests/uns06b_regress.rs, web_utils.rs, utils show.rs only, and
inflight-B.txt says "session.rs, web.rs, webseed.rs NOT changed". B89-RW29 touches test files only.
Required change: drop R4 and the session.rs overlap row; sec. 0 and sec. 6 say wave 1 needs no ruling (re-check
inflight-B at code time).

## Wave-1 should-fix (not blocking)

F8 (order by reach; item 35). session.rs:4938, :5254; peer_mgr.rs:3808-3814.
Item 35 is the most reachable UB in the design (every tr_sessionInit) and needs no blocklist.rs edit: at init the table
is empty, so the observer reads only `(*self.torrents_)`, a different field from the `&mut Blocklists` of `load`.
Moving the load + version log out of `initImpl_head` into the :4938 caller on the root (`(*session).blocklists_.load(..)`
as a statement) removes it with session.rs alone. Required: split S3 into S3a (item 35, session.rs only, no B86 wait,
wave 1 now) and S3b (35b, `load_quiet`/`emit_changed`, after B86); S3b then only renames the init call.

F9 (S4 scope). torrent.rs:4085 (`torrent_queue().size()`), :4212 (`torrent_queue().remove`), :4204
(`torrents().remove`); by-id lookups :6100, :6296, :6381, :2839, :2860, :2885, :5199 (`torrents().get`).
Same whole-session write retag as Q/A3/R0. Required: add them to S4 as place accesses in their existing blocks
(booked 0), or state per site why not (e.g. not reached under a protected share).

F10 (S4, item Q; L2). torrent_queue.rs:233.
`RefCell::borrow_mut` in `get_pos(&self)` is an implicit panic site on the session thread. Required: `Cell<Vec<usize>>`
with take/put back (no panic path), or state why the borrow cannot fail and record it under L2.

F11 (S2 test lines). tests/cache_test.rs:31, :330, :365, :426, :441-444, :463-466, :532.
The oracle `OldCache` (:330, :365), the `CacheApi` trait (:426), its oracle impl (:463-466) and the differential loop
(:532) need not change: only the `Cache` adapter has to pass `tor.id()` (:441, :444) and the `read` helper (:31).
Required: list only the lines actually forced (fewer changed test lines, RULEBOOK-OPS "Migrations").

F12 (35b text). Sec. 3.2: "`update_primary_blocklist_quiet(&mut self, ..) -> usize`, the emit at the caller only
`-> Option<usize>`" states two signatures. Required: one signature, `-> Option<usize>` (None = today's early
`return 0U`, no emit).

F13 (C6 and item-4 counts). C6 lists "`&mut Cache` (in the session struct)" among the shares popped by the
`torrents(&mut self)` retag, but `cache` is `Option<Box<Cache>>` (session.rs:3691): the retag covers the Box pointer,
not the Cache. Required: drop `&mut Cache` from C6. Sec. 3.8/R5 say "14 sound, 4 move"; the A88 list has 19 setters =
11 stay raw + 1 done (blocklistSetEnabled, A88 S3) + 7 move (5 in item 32, 1 in 35b, 1 in CL). Required: "11" in sec. 0,
2, 3.8 and R5.

## Later stages only (S5-S9 and rulings)

F14 (S7, item 25; high). peer_mgr.rs:4374-4390, :2130, :2414, :2418; resume.rs:182-188; torrent.rs:488-494, :7073, :7084.
What is wrong: `add_pex(&self)` does not make the path sound. `tr_peerMgrAddPex` reads torrent memory through
`swarm.tor`: `s.session_lock()` -> `tr_swarm::unique_lock` -> `tr_torrent::unique_lock((*this).tor)` (:2130) and
`ensure_info_exists` -> `(*self.tor).session` (:2414, :2418). The callers above `add_pex` keep `&mut tr_torrent`
protected: `add_peers(tor: &mut)` resume.rs:182, `load_peers(.., tor: &mut)`, the resume `load`, `init_load_resume_
(&mut self)`, `on_tracker_response_queued(&mut self)` torrent.rs:7084. A read through `swarm.tor` (the root after S5,
a parent tag) under those protected `&mut` is UB whatever the receiver of `add_pex` is.
Required change: `tr_peerMgrAddPex` takes the lock and the session from its `tor: &tr_torrent` argument (derived from
the caller's chain) and passes the session into `ensure_info_exists`, so no torrent byte is read through `swarm.tor` on
this path; or raw receivers along the resume and tracker chains (cost them). Re-book item 25.

F15 (S5, item 30 budget). torrent.rs:5059, :5098-5103.
`init_start_decision_` as `unsafe fn` needs its own body block (the project puts a SAFETY'd block inside every
`unsafe fn`, e.g. :5124-5127), so booked = init fn +1, init block +1, init_start_decision_ fn +1, its block +1 = **+4**;
measured +3 (the init_dirs_ addTorrent block moves). Required: S5 row +3..+4 and totals updated.

F16 (S7, item 36 test cost and dependency). torrent.rs:4611; tests.
`tr_torrentRemove(` has 63 test call lines in 18 files (peer_msgs_test 27, announcer_test 12, rw15a 6, rw20b 3,
move_test 2, 13 files with 1) plus tools/difftest session_modes.rs:200; **none** in tests/session_test.rs or
tests/test_fixtures.rs. Required: "63 lines, 18 files" in sec. 3.5/S7, and the B89 dependency stated through
rpcimpl.rs:469 (B89-U6 / B86 holds) and announcer.rs:4166 (B86), not through session_test/test_fixtures.

F17 (S7, missing rows). torrent.rs:6033 `tr_torrentStart(tor: &mut)`, :6046 `tr_torrentStartNow(tor: &mut)`.
Both public `&mut` parameters are protected across `start` -> inline `run_for_torrent` -> `start_in_session_thread`
(table write, `started_` emit). Converting `start(&mut self)` alone leaves them. Required: rows as for 36 (`pub unsafe
fn(tor: *mut)`), with their callers (13 + 2 lines: session.rs, torrent.rs, rw15a/rw15b/rw18/rw27/bug72/bug86/c37/tb17
/torrents_test/rw10_webseed_golden) and budget.

F18 (missed item; S7 with 36). torrent.rs:4164-4218, :4686.
`freeTorrent(tor: Box<tr_torrent>)` takes the Box by value: Miri gives Box arguments a (weak) fn-entry protector, live
across the `doomed_` emit (:4186) whose observers re-reach the torrent by id through the table pointer (a parent tag).
Required: trace it; if confirmed, `freeTorrent(tor: *mut tr_torrent)` (callers :4686, and the BUG-13 path), booked;
it is also evidence for R2.

F19 (R1 justification). Sec. 7 R1.
(a) "D-685: may only fall" is a wrong citation: D-685 rules that unsafe moved into macros/helpers is not booked as
removed; it sets no "only fall" rule. Cite the actual budget rule or state R1 as a plain budget ruling. (b) Option (b)
"UB is Stacked-Borrows-only" does not hold for rows where the callee may free the object behind a live `&mut`
parameter: `&mut` parameters carry LLVM `noalias`/`dereferenceable`, so a free under them is a real miscompile risk.
Required: R1 recommends (a) for every "may free" row (30/BUG-86, 15/15b, 36, F18, and the item-24 rows
`recheck_completeness`, `set_download_dir`, `on_metainfo_completed`, `set_files_wanted__2_queued`), offering (b) only
for the non-freeing rows.

F20 (R5 item 16/18 closure). Sec. 7 R5, C7.
The 35 `swarm.tor` readers are sound only once the stored pointer has root provenance (S5); until then C7 makes every
read UB. Required: R5 closes 16 (except C3) and 18 "sound given S5"; if R1 declines S5, they stay open with S5.

F21 (R3 evidence). Sec. 3.7, R3.
B89 already decided: UNS-06b-notes.md (b32f817f) item (d) "NOT done, deferred ... a real removal needs the peer
identity handed out as a handle (RW-15 family)", webseed.rs unchanged (11). Required: R3 proposes RW-19b S9 as the home
(UNS-06b item (d) closed there), citing that note; drop "overlaps B89 UNS-06b".

F22 (totals, kills, error path). Sec. 0, 5, 4.
(a) Stage rows S5-S9 sum to +17..+32 (with F15: +18..+33), not "+17..+34" (sec. 5) or "+20..+33" (sec. 0): one figure.
(b) G30/M30a: the kill is a panic (`expect("the torrent has a swarm")` peer_mgr.rs:4384 / `TR_ASSERT` torrent.rs:491),
so the fixture needs a resume file with peers and the run stays in the Linux container (as sec. 4 already says for
mutations); state both. (c) The read-path flush error (cache `read` -> `flush_range` -> `tr_ioWrite` -> inline stop,
callers peer_msgs.rs:4765, inout.rs:471) is item-27 class: list it in S8 with 26d.

## Checks that passed (no change)
- Item 32 trace: every entry ends in `set_active__2` -> mediator -> inline `update_bandwidth(&mut tr_session)`
  (session.rs:6204-6236, :4034) under a protected `&mut tr_session_alt_speeds` (receivers at session_alt_speeds.rs:343,
  :364, :384, :404, :455, :618; callers session.rs:4975, :6350, :6375, :6399, :6424, :6446). RPC rows go through
  `sess_set!` with a raw `tgt` (rpcimpl.rs:301-321), so no RPC protector sits above. Order kept (log -> record -> apply;
  `load` scheduler apply before the forced set).
- 32c: the session mediator `is_active_changed(&mut self)` (session.rs:261) is re-entered from the inline user callback;
  `&self` is sound. All four impls keep state in fields usable by `&self` (Rc<Cell/RefCell>, plain `now` read); the mock's
  inherent `is_active_changed`/`time` (session_alt_speeds_test.rs:43, :54) change signature only.
- 35: peer manager observer registered in tr_session::new (session.rs:8350, peer_mgr.rs:3697) before init; the init load
  emit reads `(*self.torrents_)` under `initImpl_head`'s protected `&mut self`: real at every init.
- 35b, 26b (base), R0/C6 (minus F13), C7, 30 (BUG-86 path :5059 -> :5066), 15, 36, 26a, 26c (DHT path ends in raw
  `sendto`, tr_dht.rs:451), 18, L1, L2, A3: traces and file:line correct.
- R2: justified (an owning Box retags on every move and pops the raw table/swarm/closure children; F18 is a live
  instance of the hazard).
- Mutations: all named mutations run in the Linux dev container (sec. 4), correct for crash-capable runs (M30a panics).
- D-685 bookings: no wave-1 stage books moved unsafe as removed (Q booked 0, measured -1: correct).
