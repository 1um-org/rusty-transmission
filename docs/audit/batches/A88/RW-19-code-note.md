# RW-19 code note (A88, worker 88-C1 opus)

Design: `RW-19-design.md` r3 with review r3 (`RW-19-design-review-r3.md`, ACCEPT; A1 and L1-L5 applied inline).
Base: branch A88-RW19 at 70b1baa3 (`port` b04c6882 + design docs). One commit per stage. All builds and test runs in the
Linux dev container (`scripts/dev.sh`, CARGO_TARGET_DIR target/linux; the host has no cmake). Unsafe counts are
`scripts/count-unsafe.sh` (production = files outside `src/tests/`; tests = `src/tests/`).

## Stage 0: goldens

What changed: `crates/libtransmission/src/tests/rw18_regress.rs`, additions only (570 lines appended, no existing line
changed; D-697): 12 `rw19_*` tests (G1a, G1b, G1c, G2, G3, G4, G5, G5b, G6, G7 and the two Miri tests) with their
fixtures. No tests/mod.rs line (the file is already declared). Applied review r3 L2: the session-thread closures, the
blocklist observer, the alt-speed callback and the RPC callback only record (Mutex pushes with `if let Ok`, channel
sends with `let _ =`); every assert runs on the test thread after the wait, so a failing golden leaves its session open
instead of aborting on the session thread. G5b's hold task is `let _ = release_rx.recv_timeout(..)`.

Choices not fixed by the design:
- Fixtures: the rw18 `start`/`apply`/`stop` session (tr_sessionInit with DHT/LPD/PF/RPC off); torrents are a paused
  64 KiB torrent of four zero pieces (the rw15b `small_torrent` metainfo), no data on disk. The rw19 session tests take
  `global_state_lock` and restore the log level, as the rw18 tests do (BUG-69).
- G1 blocklist fixture: `<config>/blocklists/level1` = `10.5.6.7/8`, loaded with tr_sessionReloadBlocklists on the
  session thread (rule count 1, blocklist off checked), then the observer (A = 10.1.2.3). G1a calls
  tr_blocklistSetEnabled on the session thread (its contract), G1b goes through tr_sessionSet (`apply`), G1c through
  `tr_rpc_request_exec__2` with `{"method":"session-set","arguments":{"blocklist-enabled":true},"tag":19}` and also pins
  the exact response `{"arguments":{},"result":"success","tag":19}`.
- G2 sets speed-limit-up old+11, alt-speed-enabled flipped and rpc-port 51413 in one tr_sessionSet; expected exactly one
  callback record (new limit, old RPC port 9091, new is_active), and the RPC port is the new one afterwards.
- G6: a new torrent without resume data is verified once on add, so the test first waits for TR_STATUS_STOPPED, then
  records (activity before, activity after tr_torrentVerify) in one session-thread closure: (STOPPED, CHECK_WAIT). The
  verify worker posts its later state changes to the session thread, which the closure holds, so CHECK_WAIT is
  deterministic.
- G7 records `blocklist_enabled()` for TR_RPC_SESSION_CHANGED only, expects exactly `[true]` and the success response.
- Miri tests: the raw roots are kept as raw pointers in the closures (no `usize` round trip, which would give Miri a
  wildcard tag and hide the error).

Evidence:
| what | result |
|---|---|
| goldens on the base | `cargo test -p libtransmission --lib tests::rw18_regress`: 14 passed (2 rw18 + 12 rw19), 0 failed |
| base mutations | 12 of 12 killed: `S0-mutations.md`; logs `ci-logs/A88-S0-mutations.log` (review S01 MEDIUM-1) |
| Miri (base) | both rw19_miri tests: the expected Stacked Borrows error (protected `&mut self` popped by the raw read); `S0-mutations.md` sec. Miri; log `ci-logs/A88-S0-miri-base.log` |
| fmt / devcheck | `cargo fmt --all --check` rc 0; devcheck run before the commit |

Unsafe (count-unsafe, base 1801 = production 1238 + tests 563):
| file | before | after |
|---|---|---|
| tests/rw18_regress.rs | 4 | 32 (+28) |
| total | 1801 (p 1238, t 563) | 1829 (p 1238, t 591) |
Δp 0, Δt +28. The design estimated Δt +10..+20 ("about one block per test"); the goldens need 28: the session-thread
closures and their raw torrent reads (G3-G6: 2-3 each), the two C-API registrations and their resets (G2, G7), the
callback and observer reads (4), the fixture reload, and 7 in the two Miri tests (each raw call and the `Box::from_raw`).
No production change.
Tests range (review S01 LOW-2, accepted): stage 0 measured Δt +28 (estimate was +10..+20); the RW-19 total test
estimate is now +28..+43 with the S2-S6 rows. No stop rule applies (it is on production Δp).

## Stage 1: peer manager owner (item 17), session receivers (item 19), manager pointers (item 29)

What changed (files exactly the design's S1 list; the compiler forced no other file):
- session.rs: `tr_session__peer_mgr_unique_ptr` keeps its name, field and position; its Drop frees the manager itself
  (`drop(Box::from_raw(self.ptr_))` in its existing block, null test kept) with a plain comment, no `//|` line (review
  r3 L1). `addIncoming` becomes `pub unsafe fn addIncoming(this: *mut tr_session, socket)` (body in the existing block);
  `addTorrent` becomes `pub unsafe fn addTorrent(this: *mut tr_session, tor)`, three blocks as before: torrents().add +
  init_id, the queue add (with the id read), the manager call. The `//|` lines of both stay where they were. Two comments
  that named tr_peerMgrFree are reworded (struct note, closeImplPart2 reset). Caller :4507 ->
  `tr_session::addIncoming(session, ..)` (existing block).
- peer_mgr.rs: `tr_peerMgrFree` removed (its only caller was the Drop; grep crates, tools); its `//|` lines stay at their
  place with `// [deviation: peer_mgr.683]` pointing to the Drop (L1). `tr_peerMgrNew` passes
  `addr_of_mut!((*session).torrents_)` and `addr_of_mut!((*session).blocklists_)` in its existing block (H2; the
  timerMaker pointer of the same line is S5's). The tr_peerMgr::new comment no longer names tr_peerMgrFree.
- torrent.rs:4896 `tr_session::addTorrent(session, self as *mut Self)` (existing block; item 30 unchanged).
- tr_utp.rs:185 `tr_session::addIncoming(session, ..)` (inside the existing `unsafe fn utp_on_accept`).
- Every `.peer_mgr_.ptr_` reader compiles unchanged (no test reader edited; bug86_regress.rs untouched).

D-697, changed lines of existing tests (no test removed, no expectation changed):
| line (base) | before | after | reason |
|---|---|---|---|
| rw15b_regress.rs:138 | `(*session).addIncoming(socket);` | `tr_session::addIncoming(session, socket);` | item 19: addIncoming takes the raw receiver; same call inside the existing unsafe block |
| rw15c_regress.rs:201 | `(*session).addIncoming(socket);` | `tr_session::addIncoming(session, socket);` | item 19, as above |
| rw15f_regress.rs:167 | `(*s).addIncoming(tr_peer_socket::new__2(&*s, &addr, fd1));` | `tr_session::addIncoming(s, tr_peer_socket::new__2(&*s, &addr, fd1));` | item 19, as above |
| rw15f_regress.rs:169 | `(*s).addIncoming(tr_peer_socket::new__2(&*s, &addr, fd2));` | `tr_session::addIncoming(s, tr_peer_socket::new__2(&*s, &addr, fd2));` | item 19, as above |

Records (on this commit): DEVIATIONS peer_mgr.683 (tr_peerMgrFree gone, Drop is the deleter), peer_mgr.684
(addr_of_mut! manager pointers), session.607 (raw addIncoming/addTorrent). No DECISIONS line needed.

Tests (Linux dev container), before on the S0 commit 4befa6bc, after on this change:
`cargo test -p libtransmission --lib -- rw15 rw18 rw19 rw22 rw27 peer_mgr session torrent blocklist cache`:
before 239 passed, 0 failed; after 239 passed, 0 failed; the sorted lists of test names are identical (includes the 12
rw19 goldens; G3 pins addTorrent's order). `cargo fmt --all --check` rc 0; line-check (host build of tools/line-check)
session.rs, peer_mgr.rs, torrent.rs, tr_utp.rs rc 0; devcheck run before the commit.

Unsafe (count-unsafe; before = S0 commit):
| file | before | after | booked |
|---|---|---|---|
| peer_mgr.rs | 181 | 179 | -2: tr_peerMgrFree fn and its block removed (its `Box::from_raw` went into the Drop's existing block: 0) |
| session.rs | 273 | 274 | +1: addIncoming `unsafe fn`; addTorrent stays fn + 3 blocks; Drop block kept (0) |
| torrent.rs | 193 | 193 | 0 (call in the existing block) |
| tr_utp.rs | 9 | 9 | 0 |
| tests/rw15b_regress.rs, rw15c_regress.rs, rw15f_regress.rs | 3, 2, 9 | 3, 2, 9 | 0 (calls inside existing blocks) |
| total | 1829 (p 1238, t 591) | 1828 (p 1237, t 591) | **Δp -1, Δt 0** (design row: -1 / 0) |

## Stage 2: drop `announcer_udp_mediator_` (item 11, session part) and R1a getters (item 33)

What changed (files exactly the S2 list after review r3 A1: session.rs, tests/session_test.rs, tests/test_fixtures.rs;
the compiler forced no other file; announcer_udp.rs is not touched, its dead `&mut tr_session__AnnouncerUdpMediator`
impl and doc text stay for S7):
- session.rs: the field `announcer_udp_mediator_` is removed from `tr_session` (with its null initialiser in
  `tr_session::new`); the announcer UDP object is created at the same statement with
  `create(Box::new(tr_session__AnnouncerUdpMediator::new(this)) as Box<dyn tr_announcer_udp__Mediator>)` (served by the
  Box impl of `tr_announcer_udp__IntoMediator`), the same `this`. The session.581 field comment names the field too.
  No `//|` line moved (review r3 L1): the session.h lines on the field stay in the field-list comments.
- session.rs: `tr_sessionIsIncompleteDirEnabled`, `tr_sessionGetPaused`, `tr_sessionIsUTPEnabled` become
  `pub fn(session: &tr_session) -> bool` (each was `pub unsafe fn(*const tr_session)` with one block); the
  `TR_ASSERT!(!session.is_null())` lines go (the reference makes the upstream assert hold), `//|` lines in place,
  `[deviation: session.608]` tag on each. torrent.rs:4871 compiles unchanged (it passes `&*session`, its block stays for
  the raw `self.session` deref).

D-697, changed lines of existing tests (no test removed, no expectation changed):
| line (base) | before | after | reason |
|---|---|---|---|
| session_test.rs:256 | `EXPECT_EQ!(value, unsafe { tr_sessionIsIncompleteDirEnabled(session) });` | `EXPECT_EQ!(value, tr_sessionIsIncompleteDirEnabled(unsafe { &*session }));` | item 33: the getter takes `&tr_session`; the block moves into the argument (deref of the raw fixture pointer) |
| session_test.rs:267 | same as :256 | same as :256 | item 33, as above |
| session_test.rs:1066 | `let utp = \|\| tr_sessionIsUTPEnabled(s);` | `let utp = \|\| tr_sessionIsUTPEnabled(&*s);` | item 33: `&*s` inside the existing outer unsafe |
| session_test.rs:1117 | `EXPECT_TRUE!(tr_sessionIsUTPEnabled(session));` | `EXPECT_TRUE!(tr_sessionIsUTPEnabled(&*session));` | item 33, as above |
| test_fixtures.rs:855 | `.. && unsafe { tr_sessionIsIncompleteDirEnabled(unsafe { &*self.session_ }) } { ..` | `.. && tr_sessionIsIncompleteDirEnabled(unsafe { &*self.session_ }) { ..` | item 33: the outer `unsafe` of the call is unused and removed (Δt -1); the inner deref block stays |

Records (on this commit): DEVIATIONS session.581 (text and lines: the announcer_udp_mediator_ field is gone too;
session.h:1477, :1484 added), new session.608 ("RW-17 raw getters back to `&tr_session`"). announcer_udp.502 stays
unchanged until S7 (A1). No DECISIONS line needed.

Tests (Linux dev container), before on the S1 commit 8405d218, after on this change:
`cargo test -p libtransmission --lib -- rw15 rw18 rw19 rw22 rw27 peer_mgr session torrent blocklist cache announcer_udp`
(the S1 set plus `announcer_udp`, design sec. 3 (b) for the field removal): before 264 passed, 0 failed; after 264
passed, 0 failed; the sorted lists of test names are identical (includes the 12 rw19 goldens and 25 announcer_udp
tests). Build: no warning. `cargo fmt --all --check` rc 0; line-check (host build of tools/line-check) session.rs,
session_test.rs, test_fixtures.rs rc 0; devcheck rc 0.

Unsafe (count-unsafe; before = S1 commit):
| file | before | after | booked |
|---|---|---|---|
| session.rs | 274 | 268 | -6: three getters, `unsafe fn` and block each |
| tests/session_test.rs | 118 | 118 | 0 (blocks moved into the argument / existing outer block) |
| tests/test_fixtures.rs | 41 | 40 | -1: the call's outer block |
| total | 1828 (p 1237, t 591) | 1821 (p 1231, t 590) | **Δp -6, Δt -1** (design row: -6 / -1) |

## Stage 3: setSettings/initImpl chain (item 8), set_blocklist_enabled session part (item 9), alt load (item 31)

Worker 88-C3 opus. Base: A88-RW19 rebased onto `port` d5807140 (code e958a99a, cell B83): S0 15300c3f, S1 c4f30a7d,
S2 b7947bc2, evidence 35138a48 (rebase: one DEVIATIONS.md append conflict in S1, both sides kept, no duplicate id; no
code conflict). After the rebase the S2 filter set passed 274/0 (264 + 10 new B83 bug86 tests matched by `torrent`/
`session`); no B83 line calls an API S1/S2 changed (grep of `git diff b04c6882 port -- crates` for tr_peerMgrFree,
addIncoming, addTorrent, announcer_udp_mediator_, the three S2 getters: no added line).

What changed (files exactly the S3 list: session.rs, session_alt_speeds.rs, blocklist.rs, tests/rw18_regress.rs; the
compiler forced no other file):
- initImpl -> `initImpl_head(&mut self, data) -> crate::shim::RecursiveRawGuard`: today's body up to the version log,
  returning its `lock`. Every initImpl `//|` line stays in the head at its place (review r3 L1), with
  `[deviation: session.610]` pointing to the caller. The caller (tr_sessionInit's session-thread closure), in its
  existing block on the Box::into_raw root: `let lock = (*session).initImpl_head(&data); tr_session::setSettings(session,
  &data.settings, true); tr_utp_init(session); drop(lock);` (review r3 M3). The utp user data is now the root.
- `pub unsafe fn setSettings(this: *mut tr_session, settings, force)`: one block (the former setSettings__2 block) holds
  the two upstream TR_ASSERTs, setSettings__2(this, ..), `tr_session_alt_speeds::load(addr_of_mut!((*this).alt_speeds_),
  ..)`, and the rpc server load/start through `(*this).rpc_server_.as_deref_mut().unwrap()` (the existing unwrap, one, as
  before). Callers: the init closure above, the tr_sessionSet closure (existing block), rw18_regress.rs `apply_forced`.
- blocklist.rs: `set_enabled` -> `set_enabled_quiet(&mut self)` (the loop) + `emit_changed(&self)` defined right after
  it, so `//| changed_.emit();` keeps its place before `//| void Blocklists::load` (L1).
- session.rs: `set_blocklist_enabled_quiet(&mut self)` = settings write + `set_enabled_quiet`; the wrapper
  `set_blocklist_enabled` = quiet + `self.blocklists_.emit_changed()` stays for rpcimpl.rs and session_test.rs:382
  until S6. setSettings__2 and tr_blocklistSetEnabled call `(*this).set_blocklist_enabled_quiet(v);
  (*this).blocklists_.emit_changed();` in their existing blocks (rw18 trace line after both, unchanged).
- session_alt_speeds.rs: `pub(crate) unsafe fn load(this: *mut Self, settings)`; the three statements in one block,
  same order (`settings_ = settings`, update_scheduler, set_active__2); `let this = self` gone.
- Review r3 L2: no assert, unwrap or panic was added on the session thread or in an `extern "C"` callback. The two
  TR_ASSERTs of setSettings and initImpl's are upstream's and unchanged; the rpc_server_ unwrap is the pre-existing one.
- Review r3 L5: `initImpl_head(&mut self)` stays live across the blocklist load emit (`blocklists_.load` emits, the peer
  manager's observer reads `(*self.torrents_)`); pre-existing, table empty at init. LEFT item 35, home RW-19b with
  the H-class rests (D-9430).

D-697, changed lines of existing tests (no test removed, no expectation changed):
| line (S2) | before | after | reason |
|---|---|---|---|
| rw18_regress.rs:95 | `(*sp.get()).setSettings(&*vp.get(), true);` | `tr_session::setSettings(sp.get(), &*vp.get(), true);` | item 8: setSettings takes the raw receiver; same call inside the existing block |
| rw18_regress.rs:1128 | `unsafe { (*bl).set_enabled(true) };` | `unsafe {` / `(*bl).set_enabled_quiet(true);` / `(*bl).emit_changed()` / `};` (rustfmt splits it) | item 9: the split; the S3 call line named in design sec. 3 |
| rw18_regress.rs:1174 | `unsafe { (*p).load(settings) };` | `unsafe { tr_session_alt_speeds::load(p, settings) };` | item 31: raw `load`; the S3 call line named in design sec. 3 |

Records (on the S3 commit 930b3d29): DEVIATIONS blocklist.107 (set_enabled split), session.609 (quiet + emit at the
session callers, wrapper kept), session.610 (initImpl head, setSettings and tr_utp_init on the root in the caller),
session.611 (setSettings raw receiver), session_alt_speeds.008 (raw load). DECISIONS D-9430 (this stage).

Site mutations (on 930b3d29, Linux dev container, `cargo test -p libtransmission --lib rw19_`, reverted with
`git checkout`, tree clean after each): **3 of 3 killed, each only by its golden** (11 passed, 1 failed, rc 101):
| mutation | site | failed (only) |
|---|---|---|
| M1c | emit_changed removed in tr_blocklistSetEnabled | rw19_blocklist_set_enabled_observer (`[]`) |
| M1e | emit_changed removed after the quiet call in setSettings__2 | rw19_session_set_blocklist_observer (`[]`) |
| M1f | emit removed from the kept wrapper set_blocklist_enabled | rw19_rpc_session_set_blocklist_observer (`[]`) |
Log: `ci-logs/A88-S3-mutations.log`.

Miri (same command as `S0-mutations.md` "Miri (base)", on 930b3d29): rc 0; both rw19_miri tests "clean", failing rows
0 (the base showed the Stacked Borrows error on both). Log: `ci-logs/A88-S3-miri.log`.

Tests (Linux dev container), before on the rebased S2 head (b7947bc2), after on this change:
`cargo test -p libtransmission --lib -- rw15 rw18 rw19 rw22 rw27 peer_mgr session torrent blocklist cache announcer_udp`:
before 274 passed, 0 failed; after 274 passed, 0 failed; the sorted lists of test names are identical. Build: no
warning. `cargo fmt --all --check` rc 0; line-check (host build of tools/line-check) session.rs, session_alt_speeds.rs,
blocklist.rs rc 0; devcheck rc 0 (findings 0).

Unsafe (count-unsafe). After S2 the branch read 1821 (p 1231, t 590); B83 moved the base (its own figures: production
-3, tests +6), so the rebased S2 head reads **1824 (p 1228, t 596)**. S3 against that:
| file | before | after | booked |
|---|---|---|---|
| session.rs | 268 | 268 | setSettings `unsafe fn` +1 (its one block kept); initImpl's utp block merged into the caller's existing block (-1 measured, booked 0, D-685); init/blocklist calls in existing blocks (0) |
| session_alt_speeds.rs | 7 | 8 | load `unsafe fn` +1; its one block replaces the old set_active__2 block (0) |
| blocklist.rs | 0 | 0 | 0 |
| tests/rw18_regress.rs | 32 | 32 | 0 (calls in existing blocks) |
| total | 1824 (p 1228, t 596) | 1825 (p 1229, t 596) | **measured Δp +1, Δt 0; booked Δp +2, Δt 0** (design row +2 / 0..+1; review r3 L3 predicted measured +1) |

## Stage 4: tr_torrentStop (item 21, stop_ptr of item 20), tr_torrentSetLocation (item 22, C-API part), tr_ioWrite call (item 28)

Worker 88-C4 opus. Base: A88-RW19 9b49b8e5 (S3 + notes, on `port` d5807140). Code commit 59a007d4.

What changed (files exactly the S4 list: torrent.rs, inout.rs, tests/rw15e_regress.rs, rw27_regress.rs, c37_regress.rs,
move_test.rs, torrents_test.rs, rw18_regress.rs; the compiler forced no other file: rpcimpl.rs:1248 still calls
`set_location(&mut self)`, kept until S6; transmission.rs:1222/:1307 re-export text unchanged; grep finds no caller in
crates/daemon, crates/utils or tools):
- torrent.rs Stop: `pub unsafe fn tr_torrentStop(tor: *mut tr_torrent)` at the place of the old fn = the old stop_ptr
  body (`tr_isTorrent_ptr`, lock block, one field block that sets `start_when_stable_`/`set_dirty` and reads session and
  id), then `tr_torrent::stop_by_id(session, id)`. `stop_ptr` is removed; its caller do_idle_work_queued (:1914) calls
  `tr_torrentStop(this)` in its existing block. New helpers after the fn (no `//|` lines, review r3 L1):
  `pub(crate) fn stop_by_id(session, id)` = the `run_for_torrent(.., stop_now)` block, reached from both forms;
  `pub(crate) fn stop_mut(&mut self)` = the old `&mut` body (`tr_isTorrent`, lock block, fields, `stop_by_id`) for the
  `&mut self` callers: set_location_in_session_thread (:5304) and inout.rs tr_ioWrite (:546) (items 24/28 LEFT, RW-19b).
- torrent.rs SetLocation: `set_location(&mut self, ..)` (kept until S6) is one call to `pub(crate) fn
  tr_torrent::set_location_by_id(session, id, location, move_from_old_path, setme_state)`, which holds the former body
  at its place with its `//|` lines: the TR_LOC_MOVING store first (caller's thread, torrent.592), then the
  `run_for_torrent_with` block (ERROR store when gone). `pub unsafe fn tr_torrentSetLocation(tor: *mut tr_torrent, ..)`
  keeps the order tr_isTorrent, location present, location non-empty, then one block reads `((*tor).session,
  (*tor).id())`, then `set_location_by_id`. A block-local `fn tr_isTorrent(*const tr_torrent) -> bool {
  tr_isTorrent_ptr(tor) }` keeps the logged text `tr_isTorrent(tor)` (review r2 L2; torrents_test invalidArgsAreLogged
  counts the same lines and passes).
- Review r3 L1: no `//|` line added, removed or moved (`git diff 9b49b8e5 59a007d4 | grep '^[-+]//|'` is empty);
  line-check torrent.rs, inout.rs, move_test.rs, torrents_test.rs OK. Review r3 L2: no assert, unwrap or panic added on
  the session thread or in an `extern "C"` callback (the new G5b wait records `activity()` only; its assert runs on the
  test thread). Review r3 L3 (Stop dedupe counts as moved): booked 0, see the unsafe table.
- Review S01 LOW-1 (G5b): applied here (G5b is an S4 golden): G5b now waits for TR_STATUS_STOPPED (the verify a new
  torrent gets on add) before it holds the session thread, as G6 does, so the off-thread call exercises only the store.

D-697, changed lines of existing tests (no test removed, no expectation changed; lines of 9b49b8e5):
| line | before | after | reason |
|---|---|---|---|
| rw15e_regress.rs:252 | `tr_torrentStop(torr_mut(tor));` | `// SAFETY: ..` / `unsafe { tr_torrentStop(tor) };` | item 21: tr_torrentStop takes the raw pointer; the callback's raw `tor` is passed as is (no `&mut` made) |
| rw15e_regress.rs:327 | same as :252 | same as :252 | item 21, as above |
| rw27_regress.rs:408 | `tr_torrentStop(torr_mut(p as *mut tr_torrent))` | `// SAFETY: ..` / `unsafe { tr_torrentStop(p as *mut tr_torrent) }` | item 21, as above |
| c37_regress.rs:205 | `steps(Box::new(\|t\| tr_torrentStop(torr_mut(t))));` | `// SAFETY: ..` / `steps(Box::new(\|t\| unsafe { tr_torrentStop(t) }));` | item 21, as above |
| move_test.rs:363 | `tr_torrentSetLocation(torr_mut(tor), Some(..), true, Some(state_p));` | `// SAFETY: ..` / `unsafe { tr_torrentSetLocation(tor, Some(..), true, Some(state_p)) };` | item 22: tr_torrentSetLocation takes the raw pointer |
| torrents_test.rs:143 | `tr_torrentSetLocation(&mut orphan, None, false, None);` | `// SAFETY: ..` / `unsafe { tr_torrentSetLocation(&mut *orphan as *mut tr_torrent, None, false, None) };` | item 22, as above (`orphan` is a `Box<tr_torrent>`, so `&mut *orphan`); the null-session case still logs one line |
| rw18_regress.rs:949 (G4) | `tr_torrentStop(&mut *(t as *mut tr_torrent));` | `tr_torrentStop(t as *mut tr_torrent);` | item 21: the G4 call line (design sec. 4 S4), inside the existing closure block |
| rw18_regress.rs:971-976 (G5) | `tr_torrentSetLocation(&mut *(t as *mut tr_torrent), Some(&loc), false, Some(state),);` (6 lines) | `tr_torrentSetLocation(t as *mut tr_torrent, Some(&loc), false, Some(state));` (rustfmt joins it) | item 22: the G5 call line, inside the existing closure block |
| rw18_regress.rs:1009 (G5b) | `tr_torrentSetLocation(unsafe { &mut *tor }, Some(&loc), false, Some(state));` | `unsafe { tr_torrentSetLocation(tor, Some(&loc), false, Some(state)) };` | item 22: the G5b call line; the block moves from the argument to the call |
| rw18_regress.rs after :993 and :1012 (G5b) | - | 8 lines: the `first_done` poll of `activity() == TR_STATUS_STOPPED` on the session thread; 1 line `assert!(first_done, ..)` on the test thread | review S01 LOW-1: wait for the verify on add first (added lines, G6's pattern) |

Records (on the code commit 59a007d4): DEVIATIONS torrent.557 (lines list refreshed to the current tags; text extended:
public tr_torrentStop/tr_torrentSetLocation from safe `&mut` to `unsafe fn(*mut)` with the by-id helpers, stop_ptr
gone, `&mut` callers via stop_mut/set_location). DECISIONS D-9440 (this stage).

Site mutation (on 59a007d4, Linux dev container, `cargo test -p libtransmission --lib rw19_`, reverted with
`git checkout`, tree clean after): **M5c killed, only by its golden** (11 passed, 1 failed, rc 101):
| mutation | site | failed (only) |
|---|---|---|
| M5c | TR_LOC_MOVING store removed from set_location_by_id (torrent.rs:5399) | rw19_set_location_off_thread_stores_moving (read -1, want 0 = TR_LOC_MOVING) |
Log: `ci-logs/A88-S4-mutations.log`.

Tests (Linux dev container), before on 9b49b8e5, after on 59a007d4:
`cargo test -p libtransmission --lib -- rw15 rw18 rw19 rw22 rw27 peer_mgr session torrent blocklist cache announcer_udp move c37 inout`
(the S3 set plus `move`, `c37`, `inout` for move_test, c37_regress and tr_ioWrite): before 307 passed, 0 failed; after
307 passed, 0 failed; the sorted lists of test names are identical. Build: no warning. `cargo fmt --all --check` rc 0;
devcheck rc 0 (findings 0).

Unsafe (count-unsafe; before = 9b49b8e5, 1825 = p 1229 + t 596):
| file | before | after | booked |
|---|---|---|---|
| torrent.rs | 193 | 194 | +2: tr_torrentSetLocation `unsafe fn` +1 and its session/id block +1. Stop: 6 before (tr_torrentStop lock block + closure block; stop_ptr fn, lock block, field block, closure block), 5 after (tr_torrentStop fn, lock block, field block; stop_by_id closure block; stop_mut lock block): the lost keyword is the second `stop_now` closure block, now one block in `stop_by_id` reached from both forms, a move into a helper, booked 0 (D-685, review r3 L1/L3), measured -1. do_idle_work_queued, set_location_in_session_thread and set_location: calls in existing blocks or safe helpers (0) |
| inout.rs | 3 | 3 | 0 (`tor.stop_mut()` is a safe call) |
| tests/rw15e_regress.rs | 13 | 15 | +2: one block per call site (:252, :327); `torr_mut` hid its unsafe in the safe bridge |
| tests/rw27_regress.rs | 5 | 6 | +1 (:408) |
| tests/c37_regress.rs | 3 | 4 | +1 (:205) |
| tests/move_test.rs | 15 | 16 | +1 (:363) |
| tests/torrents_test.rs | 16 | 17 | +1 (:143) |
| tests/rw18_regress.rs | 32 | 33 | +1: the G5b verify-on-add wait (review S01 LOW-1); the G4/G5 call lines stay in their closure blocks and G5b's block moved from the argument to the call (0) |
| total | 1825 (p 1229, t 596) | 1833 (p 1230, t 603) | **measured Δp +1, Δt +7; booked Δp +2, Δt +7** (design row +2 / +0..+9; review r3 L3 predicted measured +1) |

Running total after S4 (count-unsafe on the branch): production 1230, tests 603. Booked production from the
post-B83 base 1228: S3 +2, S4 +2 = 1232 booked; measured 1230 (the two merges, S3 utp block and S4 Stop dedupe, are
booked 0 and measured -1 each). No stop rule fires (measured +1 is below the S4 row +2).

## Stage 5: RW-17b `timerMaker(&self)` (item 6)

Worker 88-C5 opus. Base: A88-RW19 3a9e8c45 (S4 + note). Code commit c70df0a2.

Precondition (design S5, re-checked first): no maker mutates state on create. EvTimerMaker::create reads `event_base_`
only; port_forwarding.rs MockMaker clones two `Rc`s; DhtTest__MockTimerMaker wraps `real_timer_maker_.create()`;
IPCacheTest__MockTimerMaker is a unit struct; handshake_test Rw12ManualTimerMaker clones an `Arc`; difftest lib_dht
MockTimerMaker wraps its EvTimerMaker. The stage proceeds.

What changed (files exactly the S5 list; `cargo check --workspace --tests` forced no other file):
- timer.rs: `TimerMaker::create`, `create__2`, `create__3` take `&self`. timer_ev.rs: the trait impl and the inherent
  `EvTimerMaker::create` take `&self`.
- session.rs: `tr_session::timerMaker(&self) -> &dyn TimerMaker` (`as_deref()`); the four session mediators' inherent
  `timer_maker`/`timerMaker` and their trait impls take `&self` and return `&dyn TimerMaker` (lines 391, 431, 490, 537,
  712, 748, 823, 847). The callers `(*this).timerMaker().create__2(..)` (:6716, :8359-8363) compile unchanged.
- Mediator traits: handshake.rs:54, tr_lpd.rs:108, ip_cache.rs:90, port_forwarding.rs:63, tr_dht.rs:259 ->
  `fn timer_maker(&self) -> &dyn TimerMaker` (tr_lpd: `timerMaker`).
- Beyond the design's line list, same files: handshake.rs:224 and tr_lpd.rs:564, :568 reach the maker through
  `mediator()` instead of `mediator_mut()` (no `&mut` mediator is formed for a `&self` call); ip_cache.rs `tr_ip_cache::new`
  drops `mut` from `mediator_in` (no longer needed). tr_dht.rs:547-551 compile unchanged.
- peer_mgr.rs: `HandshakeMediator::new` and `tr_peerMgr::new` take `timer_maker: *const (dyn TimerMaker + 'static)`; the
  field stays `NonNull<dyn TimerMaker>` (built with `cast_mut()`, only ever read through `as_ref`); `HandshakeMediator::
  timer_maker(&self) -> &dyn TimerMaker` uses `as_ref()` in its existing block; `tr_peerMgrNew` passes
  `(*session).timerMaker() as *const dyn TimerMaker` in its existing block (the H2 maker pointer: from `&dyn`, no
  `&mut tr_session`). `(*timer_maker).create__2(..)` in tr_peerMgr::new compiles unchanged.
- port_forwarding.rs (its `#[cfg(test)] mod tests_bug43b`): MockMaker `create(&self)`, MockMediator `timer_maker(&self)`.
- tools/difftest: lib_dht.rs MockTimerMaker `create(&self)` and MockMediator `timer_maker(&self)`;
  difftest_peer/session_modes.rs MediatorMock `timer_maker(&self)`. `cargo build -p difftest` rc 0, no warning.
- Source-compatible, not edited (grep + `cargo check`): announcer.rs:621, rpc_server.rs:2092, peer_io.rs:911,
  peer_msgs.rs:2644, tr_utp.rs:383, webseed.rs:357, watchdir_*.rs and crates/daemon/src/daemon.rs:825-826 (`&mut dyn
  TimerMaker` params still accept the maker and call `create(&self)`). No B83 or track C file touched. `let mut` makers in
  timer_test/port02c_timer_regress/bug83_regress/announcer_udp_test stay (no warning in the build).
- Review r3 L1: no `//|` line added, removed or moved (`git diff 3a9e8c45 c70df0a2 | grep '^[-+]//|'` empty); the
  `[deviation: timer.001]` tags are plain comment lines. Review r3 L2: no assert, unwrap or panic added anywhere (the
  only touched `unwrap` is the existing `timer_maker_.as_deref_mut().unwrap()` -> `as_deref().unwrap()`).

D-697, changed lines of existing tests (no test removed, no expectation changed; every line is a receiver/return type of
a mock maker or mediator, forced by the trait signatures; lines of 3a9e8c45):
| line | before | after | reason |
|---|---|---|---|
| dht_test.rs:742 | `pub fn create(&mut self) -> ..` | `pub fn create(&self) -> ..` | item 6: MockTimerMaker inherent create matches the `&self` trait |
| dht_test.rs:757 | `fn create(&mut self) -> ..` | `fn create(&self) -> ..` | item 6: TimerMaker impl |
| dht_test.rs:832, :834 | `pub fn timer_maker(&mut self) -> &mut dyn TimerMaker` / `return &mut self.mock_timer_maker_;` | `(&self) -> &dyn TimerMaker` / `return &self.mock_timer_maker_;` | item 6: mediator accessor |
| dht_test.rs:899 | `fn timer_maker(&mut self) -> &mut dyn TimerMaker {` | `fn timer_maker(&self) -> &dyn TimerMaker {` | item 6: tr_dht mediator trait impl |
| handshake_test.rs:164 | `pub fn timer_maker(&mut self) -> &mut dyn TimerMaker {` | `pub fn timer_maker(&self) -> &dyn TimerMaker {` | item 6: mock mediator accessor (body `(*self.session_).timerMaker()` unchanged) |
| handshake_test.rs:246 | `fn timer_maker(&mut self) -> &mut dyn TimerMaker { .. }` | `fn timer_maker(&self) -> &dyn TimerMaker { .. }` | item 6: trait impl |
| handshake_test.rs:1273 | `fn create(&mut self) -> ..` | `fn create(&self) -> ..` | item 6: Rw12ManualTimerMaker |
| handshake_test.rs:1284 | `fn timer_maker(&mut self) -> &mut dyn TimerMaker { &mut self.maker }` | `fn timer_maker(&self) -> &dyn TimerMaker { &self.maker }` | item 6: Rw12TimerMediator |
| ip_cache_test.rs:55, :64 | `create(&mut self)` (inherent, impl) | `create(&self)` | item 6: IPCacheTest__MockTimerMaker |
| ip_cache_test.rs:150, :152 | `pub fn timer_maker(&mut self) -> &mut dyn TimerMaker` / `return &mut self.timer_maker_;` | `(&self) -> &dyn TimerMaker` / `return &self.timer_maker_;` | item 6: mock mediator accessor |
| ip_cache_test.rs:165, :274, :393, :447, :554, :639 | `fn timer_maker(&mut self) -> &mut dyn TimerMaker {` | `fn timer_maker(&self) -> &dyn TimerMaker {` | item 6: trait impls of the mock and the five local mediators (bodies unchanged) |
| lpd_test.rs:125 | `pub fn timerMaker(&mut self) -> &mut dyn TimerMaker {` | `pub fn timerMaker(&self) -> &dyn TimerMaker {` | item 6: mock mediator accessor |
| lpd_test.rs:195 | `fn timerMaker(&mut self) -> &mut dyn TimerMaker { .. }` | `fn timerMaker(&self) -> &dyn TimerMaker { .. }` | item 6: trait impl |
| port_forwarding.rs:655 (tests_bug43b) | `fn create(&mut self) -> ..` | `fn create(&self) -> ..` | item 6: MockMaker |
| port_forwarding.rs:676-677 (tests_bug43b) | `fn timer_maker(&mut self) -> &mut dyn TimerMaker {` / `&mut self.maker` | `(&self) -> &dyn TimerMaker {` / `&self.maker` | item 6: MockMediator |
| difftest lib_dht.rs:107 | `fn create(&mut self) -> ..` | `fn create(&self) -> ..` | item 6: difftest MockTimerMaker |
| difftest lib_dht.rs:149-150 | `fn timer_maker(&mut self) -> &mut dyn TimerMaker {` / `&mut self.timers` | `(&self) -> &dyn TimerMaker {` / `&self.timers` | item 6: difftest MockMediator |
| difftest session_modes.rs:570 | `fn timer_maker(&mut self) -> &mut dyn TimerMaker {` | `fn timer_maker(&self) -> &dyn TimerMaker {` | item 6: difftest MediatorMock |

Records (on the code commit c70df0a2): DEVIATIONS new row timer.001 (`&self` maker/accessors, upstream non-const;
tags at timer.rs, timer_ev.rs, session.rs, handshake.rs, tr_lpd.rs, ip_cache.rs, port_forwarding.rs, tr_dht.rs,
peer_mgr.rs), peer_io.118 text (the timerMaker call now forms `&tr_session`). DECISIONS D-9450 (this stage).

No golden and no site mutation for S5 (design sec. 3 (c): signature only).

Tests (Linux dev container), before on 3a9e8c45, after on the S5 change:
`cargo test -p libtransmission --lib -- rw15 rw18 rw19 rw22 rw27 peer_mgr session torrent blocklist cache announcer_udp move c37 inout timer dht handshake lpd ip_cache port_forwarding`
(the S4 set plus the S5 filters `timer dht handshake lpd ip_cache port_forwarding`): before 416 passed, 0 failed, 5
ignored; after 416 passed, 0 failed, 5 ignored; the sorted lists of the 421 test names are identical. `cargo check
--workspace --tests` rc 0, no warning (daemon and difftest included); `cargo build -p difftest` rc 0. `cargo fmt --all
--check` rc 0; line-check (host build of tools/line-check) on the 12 changed translated files rc 0; devcheck rc 0
(findings 0).

Unsafe (count-unsafe; before = 3a9e8c45, 1833 = p 1230 + t 603): every file unchanged (per-file output identical).
| file | before | after | booked |
|---|---|---|---|
| peer_mgr.rs | 179 | 179 | 0: `as_mut` -> `as_ref` and the `*const` cast in existing blocks |
| session.rs, timer.rs, timer_ev.rs, handshake.rs, tr_lpd.rs, ip_cache.rs, port_forwarding.rs, tr_dht.rs | - | same | 0: signatures only; mediator bodies keep their one existing block |
| tests/dht_test.rs, handshake_test.rs, ip_cache_test.rs, lpd_test.rs | - | same | 0 |
| total | 1833 (p 1230, t 603) | 1833 (p 1230, t 603) | **measured Δp 0, Δt 0; booked Δp 0, Δt 0** (design row 0 / 0) |
D-685: no block moved or merged, so booked equals measured. Running total after S5: production 1230 measured, 1232
booked (post-B83 base 1228; S3 +2, S4 +2, S5 0); tests 603.

## Stage 6: sess_set! (item 5), blocklist row (item 9), set_location (item 22), Verify (item 23), R1b (item 34)

Worker 88-C6 opus. Base: A88-RW19 d112ba63 (S5 + note; rebased on B83, so rpcimpl.rs is the post-B83 file). Code commit
76d39ac6. The design's rpcimpl.rs lines are pre-B83; re-located by name: `sess_set!`/`sess_get!` :301-337, torrentVerify
:504-514, torrentSetLocation :1236-1253, `SessionSetter`/`session_rows!` :1754-1775, rows :1781-2120, sessionSet :2149.

What changed (files: the S6 list, plus inout.rs for the comment-only review S4 LOW-1 edit the COORD allowed; the compiler
forced no other file; `cargo check --workspace --tests` rc 0, no warning; rpc_server.rs, api_compat.rs, announcer.rs,
transmission.rs and crates/daemon untouched):
- rpcimpl.rs: `SessionSetter` and the `session_rows!` setter closure take `Fn(*mut tr_session, &tr_variant)`; sessionSet
  calls `setter(session, val)` with its raw session (no `session_mut` across the setter). `sess_set!` binds `let tgt: *mut
  tr_session = $tgt;` and calls `$f($tgt, ..)` in its one `@call` block (SAFETY text updated): the 12 rows (review r3 L4:
  alt_speed_enabled, alt_speed_time_begin, alt_speed_time_day, alt_speed_time_enabled, alt_speed_time_end,
  cache_size_mib, dht_enabled, lpd_enabled, peer_port, pex_enabled, port_forwarding_enabled, utp_enabled) are unchanged
  text. Of the other 36 setter rows (48 in all, the two script rows included), 34 take `session_mut(tgt)` per expression
  (safe bridge, 0 unsafe; review r3 L4 expected about 35), the blocklist row is below, and default_trackers passes `tgt` as is to `setDefaultTrackers__raw` (its existing
  block, `as *mut tr_session` cast gone). Blocklist row: `session_mut(tgt).set_blocklist_enabled_quiet(val);
  session_ref(tgt).blocklists_.emit_changed();` (tag `[deviation: session.609]`). `sess_get!` removed; the blocklist_size
  getter calls `tr_blocklistGetRuleCount(src)` (review r3 L4: `src` is already `&tr_session`).
- rpcimpl.rs handlers, on B83's BUG-86b/86c loops (skip of ids that no longer resolve and the rpcNotify on the live `tor`
  unchanged): torrentVerify calls `tr_torrent::verify_by_id(session, id)`, torrentSetLocation calls
  `tr_torrent::set_location_by_id(session, id, location, move_flag, None)`.
- session.rs: the wrapper `set_blocklist_enabled(&mut self)` is removed; `set_blocklist_enabled_quiet` now carries the
  wrapper's `//|` body lines (same order; review S3 LOW-1: the comment on the kept wrapper is gone with it, the session.609
  comment says every caller runs quiet + emit). `tr_blocklistGetRuleCount(session: &tr_session) -> usize` (safe fn, tag
  `[deviation: session.608]`, the `TR_ASSERT` line goes as in S2).
- torrent.rs: `pub unsafe fn tr_torrentVerify(tor: *mut tr_torrent)` at the place of the old fn: block-local
  `tr_isTorrent(*const tr_torrent)` over `tr_isTorrent_ptr` (logged text unchanged; torrents_test invalidArgsAreLogged
  passes), one block reads session and id, then `verify_by_id`. `pub(crate) fn verify_by_id(session, tor_id)` holds the
  old body with its `//|` lines and its two blocks (moved, 0): the closure captures the session pointer and the id only,
  and under the session lock looks the torrent up (`torrents().get(tor_id)`; null or `is_deleting_` -> return, the same
  test as upstream's `tor != torrents().get(tor_id)`). `set_location(&mut self)` removed; the completeness move calls
  `set_location_by_id(self.session, self.id(), ..)`.
- Choice beyond the design (behaviour kept): the four `&mut self` callers of tr_torrentVerify (on_metainfo_completed,
  set_location_in_session_thread, recheck_completeness_head_, set_download_dir) call a new `verify_mut(&mut self)` =
  `tr_return_if_fail!(tr_isTorrent(tor))` then `verify_by_id`, as S4's `stop_mut`, instead of calling `verify_by_id`
  directly: the old call ran that test first (a torrent without a session logs and returns), and `verify_by_id` on a null
  session would dereference it. 0 unsafe (items 24 LEFT, RW-19b).
  For the `&mut self` callers the session-thread step reaches the torrent through the session's pointer while their
  `&mut self` is live (item 24 rest, RW-19b).
- inout.rs:545 (review S4 LOW-1): the comment is in tag form `// [deviation: torrent.557] RW-19 S4: ..`; the torrent.557
  row names inout.rs in its caller sentence.
- Review r3 L1: no `//|` line added, removed or reordered (the three `//|` lines of `set_blocklist_enabled` show in the
  diff only because the Rust lines around them changed; their order and place in the section are the same); line-check on
  session.rs, torrent.rs, inout.rs, session_test.rs, blocklist_test.rs, test_fixtures.rs, torrents_test.rs rc 0
  (rpcimpl.rs, rw18/rw27/tb17_regress.rs carry no `//@ upstream:` section). Review r3 L2: no assert, unwrap or panic added on
  the session thread or in an `extern "C"` callback.
- GRPC: no RPC response text, key or order changed: the same setters run in the same key order, the same emit after the
  same quiet part, the same getters; the handlers' skip and notify are B83's. Nothing found that could change GRPC bytes.

D-697, changed lines of existing tests (no test removed, no expectation changed; lines of d112ba63):
| line | before | after | reason |
|---|---|---|---|
| session_test.rs:382 | `unsafe { (*session).set_blocklist_enabled(value) };` | `unsafe {` / `(*session).set_blocklist_enabled_quiet(value);` / `(*session).blocklists_.emit_changed();` / `};` | item 9: the wrapper is gone; the same two parts in the existing block |
| blocklist_test.rs:88, :104, :179, :189, :199, :209, :219, :238 | `EXPECT_EQ!(n, unsafe { tr_blocklistGetRuleCount(this.base.session_) });` | `EXPECT_EQ!(n, tr_blocklistGetRuleCount(unsafe { &*this.base.session_ }));` | item 34: the getter takes `&tr_session`; the block moves into the argument |
| rw27_regress.rs:490-492 | `on_session(session, move \|\| {` / `tr_torrentVerify(torr_mut(p as *mut tr_torrent))` / `});` | `// SAFETY: ..` / `on_session(session, move \|\| unsafe {` / `tr_torrentVerify(p as *mut tr_torrent)` / `});` | item 23: tr_torrentVerify takes the raw pointer (`torr_mut` hid its unsafe) |
| rw27_regress.rs:570-572 | same as :490 | same as :490 | item 23, as above |
| tb17_regress.rs:148 | `tr_torrentVerify(torr_mut(tor));` | `tr_torrentVerify(tor);` | item 23, inside the existing `unsafe` closure |
| test_fixtures.rs:1006 | `tr_torrentVerify(torr_mut(tor));` | `// SAFETY: ..` / `unsafe { tr_torrentVerify(tor) };` | item 23 |
| torrents_test.rs:249 | `tr_torrentVerify(&mut orphan);` | `// SAFETY: ..` / `unsafe { tr_torrentVerify(&mut *orphan as *mut tr_torrent) };` | item 23 (`orphan` is a `Box<tr_torrent>`); the null-session case still logs one line |
| rw18_regress.rs:693 (G1 fixture) | `tr_blocklistGetRuleCount(sp as *const tr_session),` | `tr_blocklistGetRuleCount(&*(sp as *const tr_session)),` | item 34, inside the existing closure block |
| rw18_regress.rs:1046 (G6) | `crate::torrent::tr_torrentVerify(&mut *(t as *mut tr_torrent));` | `crate::torrent::tr_torrentVerify(t as *mut tr_torrent);` | item 23: the G6 call line (design sec. 4 S6), inside the existing closure block |

Records (on the code commit 76d39ac6): DEVIATIONS rpcimpl.450 (lines 1739, 2136; text: raw setter type, sess_get! gone),
session.608 (tr_blocklistGetRuleCount added, session.cc:1840), session.609 (wrapper gone, RPC row quiet + emit),
torrent.557 (lines refreshed; inout.rs named; raw tr_torrentVerify, verify_by_id/verify_mut, set_location(&mut self)
gone). DECISIONS D-9460 (this stage).

Site mutation (on 76d39ac6, Linux dev container, `cargo test -p libtransmission --lib rw19_`, reverted with `git checkout`,
tree clean after): **M1g killed, only by its golden** (11 passed, 1 failed, rc 101):
| mutation | site | failed (only) |
|---|---|---|
| M1g | `session_ref(tgt).blocklists_.emit_changed()` removed from the RPC blocklist-enabled row (rpcimpl.rs:1833) | rw19_rpc_session_set_blocklist_observer (`[]`, want `[(true, true)]`) |
Log: `ci-logs/A88-S6-mutations.log`.

Tests (Linux dev container), before on d112ba63, after on the S6 change:
`cargo test -p libtransmission --lib -- rw15 rw18 rw19 rw22 rw27 peer_mgr session torrent blocklist cache announcer_udp move c37 inout timer dht handshake lpd ip_cache port_forwarding rpc tb17`
(the S5 set plus `rpc` (rpcimpl, rpc_server, rw22, rs06) and `tb17`): before 473 passed, 0 failed, 7 ignored; after 473
passed, 0 failed, 7 ignored; the sorted lists of the 480 test names are identical. The after build was taken before three
comment-only edits (inout.rs tag, rpcimpl.rs blocklist comment in tag form, torrent.rs caller names); the M1g run rebuilt
on the commit (its 11 other goldens pass). `cargo fmt --all --check` rc 0; devcheck rc 0 (findings 0).

Unsafe (count-unsafe; before = d112ba63, 1833 = p 1230 + t 603):
| file | before | after | booked |
|---|---|---|---|
| rpcimpl.rs | 28 | 27 | -1: `sess_get!`'s `@call` block (its only user went to `&tr_session`); `sess_set!` keeps its one block; rows via the safe `session_mut`/`session_ref` (0) |
| session.rs | 268 | 266 | -2: tr_blocklistGetRuleCount `unsafe fn` and its block |
| torrent.rs | 194 | 196 | +2: tr_torrentVerify `unsafe fn` +1 and its session/id block +1; the two old blocks moved into `verify_by_id` (0, no merge); callers by id or `verify_mut` (0) |
| inout.rs | 3 | 3 | 0 (comment) |
| tests/rw27_regress.rs | 6 | 8 | +2: one block per call site (:490, :570) |
| tests/test_fixtures.rs | 40 | 41 | +1 (:1006) |
| tests/torrents_test.rs | 17 | 18 | +1 (:249) |
| tests/session_test.rs, blocklist_test.rs, tb17_regress.rs, rw18_regress.rs | 118, 23, 12, 33 | same | 0 (existing blocks; blocklist blocks moved into the argument) |
| total | 1833 (p 1230, t 603) | 1836 (p 1229, t 607) | **measured Δp -1, Δt +4; booked Δp -1, Δt +4** (design row -1 / +0..+6) |
D-685: no block merged or moved into an existing block, so booked equals measured. Running total after S6: production
1229 measured, 1231 booked (post-B83 base 1228; S3 +2, S4 +2, S5 0, S6 -1; the S3 and S4 merges are measured -1 each);
tests 607.

## Stage 7: dead announcer_udp.rs impl (item 11, announcer_udp part; review r3 A1)

Worker 88-C6 opus. Base: A88-RW19 f73aa601 (S6 + note); track B released announcer_udp*.rs (COORD). Code commit bb005698.

What changed (files exactly the S7 list: announcer_udp.rs, session.rs, plus the design note text; the compiler forced no
other file; `cargo check --workspace --tests` rc 0, no warning):
- announcer_udp.rs: the `impl tr_announcer_udp__IntoMediator for &mut crate::session::tr_session__AnnouncerUdpMediator`
  (dead since S2 removed the session field; grep finds no user in crates, tools or tests) is removed; the trait keeps its
  one Box impl, so `create(mediator: impl tr_announcer_udp__IntoMediator)` and every caller (session.rs, announcer_udp_test)
  compile unchanged. The trait's doc text no longer says the session keeps its mediator in a field; a
  `[deviation: announcer_udp.502]` tag notes the single impl. No `//|` line touched (the file is a rewritten-from file;
  `git diff` shows no `//|` change). No unsafe in the removed impl.
- session.rs: the session.581 comment at the create call says the Box impl is the only one (comment only).
- RW-19-design.md (review S2 LOW-1): C6, the S2 bullet and its records line, the sec. 6 paste lines (S2 without
  announcer_udp.rs, new S7 line), the "Union S0-S5" line and the records line now put the announcer_udp.rs part in S7.
- Review r3 L2: nothing runs differently; no assert, unwrap or panic added.

D-697: no existing test line changed (announcer_udp_test.rs builds the announcer with a Box mediator, unchanged).

Records (on the code commit bb005698): DEVIATIONS announcer_udp.502 (lines 1746, 1756; text: the second impl removed in S7).
DECISIONS D-9461.

No golden and no site mutation for S7 (design sec. 3 (b); review r3 A1: tests are the announcer_udp filter).

Tests (Linux dev container): before = the S6 after run (same code: S6 commit 76d39ac6 differs from that build only by
three comments), after on the S7 change, the S6 command (it contains the `announcer_udp` filter):
before 473 passed, 0 failed, 7 ignored; after 473 passed, 0 failed, 7 ignored; the sorted lists of the 480 test names are identical.
`cargo fmt --all --check` rc 0; line-check session.rs rc 0; devcheck rc 0 (findings 0).

Unsafe (count-unsafe; before = f73aa601, 1836 = p 1229 + t 607): per-file output identical.
| file | before | after | booked |
|---|---|---|---|
| announcer_udp.rs | 13 | 13 | 0: the removed impl held no unsafe |
| session.rs | 266 | 266 | 0 (comment) |
| total | 1836 (p 1229, t 607) | 1836 (p 1229, t 607) | **measured Δp 0, Δt 0; booked Δp 0, Δt 0** (review r3 A1 row 0 / 0) |
D-685: nothing moved or merged. RW-19 final (S0-S7) from the post-B83 base 1228 + 596 (S2 head): production 1229 measured,
1231 booked; from the pre-B83 base 1238 the booked total is -4 as designed (S0 0, S1 -1, S2 -6, S3 +2, S4 +2, S5 0, S6 -1,
S7 0), measured -6 (the S3 and S4 merges, review r3 L3). Tests 607: RW-19's own Δt +38 (S0 +28, S2 -1, S4 +7, S6 +4; B83 added
+6), inside the revised estimate +28..+43 (stage 0 note).

Known stale comments (S5 review LOW-2, LOW-3; both outside RW-19's files, home RW-19b):
- peer_io.rs:945 SAFETY comment still says `&mut tr_session` ... (`timerMaker`); it is now `&tr_session`. peer_io.rs is outside RW-19's files; home RW-19b.
- peer_mgr.rs:1566 holds `NonNull<dyn TimerMaker>` made from `cast_mut`; it is only read, never `as_mut`. Note only; home RW-19b.
