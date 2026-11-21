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
| base mutations | 12 of 12 killed: `S0-mutations.md` (one log per mutation kept as scratch, not committed) |
| Miri (base) | both rw19_miri tests: the expected Stacked Borrows error (protected `&mut self` popped by the raw read); `S0-mutations.md` sec. Miri |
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
