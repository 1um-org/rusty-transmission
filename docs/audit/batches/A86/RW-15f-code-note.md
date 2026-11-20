# RW-15f code step (A86, worker 86-5 opus)

Base: branch A86-RW15f at df37efbd (design r2 accepted, `RW-15f-design-review-r2.md`). Code commit 5c2493b2.
Design: `RW-15f-design.md` round 2 (sec. 4 items 1-8 and 10; item 9 and the sec. 6 rests -> RW-19 / RW-27). The
review-r2 LOW 1-5 are applied inline (sec. 2 below). No behaviour change.

## 1. Evidence
| what | log | result |
|---|---|---|
| tests before (base df37efbd) | `ci-logs/test-A86-RW15f-code-before.log` | filters `rw15 peer_mgr peer_msgs torrent webseed resume handshake c40 wishlist`: 239 passed, 0 failed, rc 0 |
| tests after (code, final form) | `ci-logs/test-A86-RW15f-code-after.log` | same filters: 239 passed, 0 failed, rc 0; the sets of test names are identical; rw15f 4/4, rw15* 24/24 |
| ASan (Linux container) | `ci-logs/test-A86-RW15f-asan.log` | `scripts/asan.sh test tests::rw15b_regress tests::rw15a_regress tests::c40_regress tests::peer_mgr_wishlist_test`: script rc 0; rw15b group 20/20 (rw15b-f; rw15f is the child module `tests::rw15b_regress::rw15f_regress`, so no separate `tests::rw15f_regress` group exists), rw15a 4/4, c40 6/6, wishlist 43/43; only LEAK(harness) |
| checks | `ci-logs/test-A86-RW15f-code-checks.log` | `cargo fmt --all --check` rc 0; clippy `-p libtransmission --all-targets -D warnings` rc 0 and `--workspace` rc 0; line-check peer_mgr.rs, peer_msgs.rs, session.rs, torrent.rs rc 0 (webseed.rs is a rewritten file with `//@ rewritten-from` markers, never line-checked: rc 1 as on the base); devcheck 0 findings; count-unsafe rc 0 |
| unsafe | `ci-logs/unsafe-A86-RW15f-before-code.log`, `-after-code.log` | peer_mgr.rs 202 -> 181 (production; tests 0 -> 0); total 1808 -> 1781 (production 1263 -> 1241, tests 545 -> 540) |

## 2. Review r2 LOW findings, as applied
- L1: `tr_peerMgrAddTorrent` keeps `TR_ASSERT!(tr_isTorrent_ptr(tor))` first; then lock, `id`, the `swarm_of(id)` assert,
  `let sw = tr_swarm::new(manager, tor)`, `(*manager).add_swarm(id, sw)`, one statement each.
- L2: `TR_ASSERT!(!tor.swarm_ptr().is_null())` before the deref in `tr_peerMgrAddPex`, in the safe
  `tr_peerMgrGetNextRequests` and, after the lookup, in `tr_peerMgrGetNextRequests_raw`; the SAFETY notes state the
  "torrent has a live swarm" invariant.
- L3: option 2: the body lives in `tr_peerMgrGetNextRequests_raw` (an `unsafe fn` with `# Safety`), the safe wrapper
  calls it in one block. Item 5 Δ -3 (merged 4, added 1), not -4.
- L4: webseed `Core` is unchanged (`callback`, `callback_data: usize`); no `unsafe impl`; `test_core()` (webseed.rs
  :766-767) unchanged. The webseed side of item 6 is `tr_webseed::create_for_swarm(tor, url, NonNull<tr_swarm>)`,
  which pairs `peer_callback_webseed` with the swarm root inside webseed.rs (no webseed enum: see sec. 4).
- L5: `close_bad_peers` is kept (now `fn(&mut tr_swarm, ..)`) and `close_and_cull` calls it, so the trace log
  `removing bad peer {}`, `bad_peers_buf.clear()` and close_peer's `TR_ASSERT!(peer.is_some())` stay, plus the
  `peer.base.swarm == s` assert of the design. Exact counts in sec. 3.

## 3. Unsafe (D-685: added, removed, merged and moved booked apart)
peer_mgr.rs production 202 -> 181 (tests 0 -> 0, the file has no test part):
| item | function | before -> after | added | removed | merged |
|---|---|---|---|---|---|
| 1 | MediatorBox Drop (`Box::from_raw`) | 0 -> 1 | +1 | | |
| 2 | add_incoming (was tr_peerMgrAddIncoming) | 6 -> 2 | | -4 (fn marker; lock, `contains_key`, session blocks) | |
| 2 | initiate_connection | 6 -> 4 | | -2 (session block; mediator block, now `mgr.handshake_mediator_.as_mediator_ptr()`) | |
| 2 | make_new_peer_connections | 6 -> 4 | | -1 (fn marker) | -1 (peerLimit + torrents_ blocks of the get_peer_candidates call) |
| 2 | get_peer_candidates :6717 | 1 -> 1 | | | |
| 3 | tr_peerMgrAddTorrent | 2 -> 2 | | | |
| 4 | tr_peerMgrAddPex | 4 -> 2 | | -2 (fn marker; manager lock block, now `s.session_lock()`) | |
| 5 | GetNextRequests (safe) + `_raw` | 7 -> 4 | +1 (safe wrapper's block) | | -4 (is_done, swarm_ptr, `is_some`, `is_none` and return blocks -> one block) |
| 6 | PeerSink, self_root, create_for_swarm | 0 | | | |
| 7 | reconnect_pulse + close_and_cull | 11 -> 6 | | | -5 (loop 1: 3 -> 1; loop 2: 3 -> 1; loop 3: 2 -> 1) |
| 7 | close_bad_peers | 3 -> 1 | | -2 (fn marker; `&*s`) | |
| 7 | enforceSessionPeerLimit | 1 -> 1 | | | |
| 8 | tr_swarmGetStats | 2 -> 1 | | -1 (fn marker) | |
| 10 | rechokeUploads session | 1 -> 0 | | -1 (`(*s.manager).session` -> `tor.session`) | |
| total | | 202 -> 181 | +2 | -13 | -10 |

Design figure: 181-183 (r1) or 183-186 after L3; the code is lower because item 7 merges 5 blocks (design: 2-4) and its
loop-1/loop-2 `swarm_ptr` derefs are booked as merges, not removals (the `(*tor).id()` deref stays in the merged block).
Other files: torrent.rs 194 -> 193 (removed 1: add_pex block); peer_msgs.rs 37 -> 37 (moved 1: create's `weak_this`
block into `create_with_sink`, shared by `create` and `create_for_swarm`); webseed.rs 13, session.rs 273 unchanged.
Tests: rw15a_regress.rs 9 -> 4 (removed 5: the blocks at :89, :131, :147, :162, :184); c40, wishlist, rw15e, rw15f 0.

## 4. Deviations from the design text (none of substance)
- Item 7: `close_and_cull` is an `impl tr_peerMgr` block written inside `reconnect_pulse`'s body, right where the
  upstream lines of the three loops are, so the `//|` lines stay above their code in order (line-check). The design
  named the method, not its place. The torrents are iterated directly (raw `*self.torrents_`, session memory, so no
  borrow of `self`); the design's id snapshot was "for the borrow shape" only and is not needed.
- Item 7: `enforceSessionPeerLimit` takes the lookup as `impl Fn(tr_torrent_id_t) -> *mut tr_swarm`
  (`|id| self.swarm_of(id)`), as the design wrote.
- Item 6 webseed: no webseed sink enum; `create_for_swarm` fixes the handler (L4: `Core` unchanged).
- Item 5: the `_raw` peer stays `*const dyn tr_peer__virtual` (`'static`), because `has_piece` is implemented on
  `dyn tr_peer__virtual + 'static` (peer_common.rs, not on the file list); the safe form takes
  `&(dyn tr_peer__virtual + 'static)`.
- Records: DEVIATIONS rows peer_mgr.669-682 and peer_msgs.477 (category p6-refactor); DECISIONS D-9210.

## 5. D-697: changed lines of existing tests (argument forms and the unsafe blocks they make unused; no expectation changes)
| line (base) | before | after | reason |
|---|---|---|---|
| c40_regress.rs:154, :155, :168 | `tr_peerMgrAddPex(tor, ..)` | `tr_peerMgrAddPex(&*tor, ..)` (block stays) | item 4: AddPex takes `&tr_torrent` |
| c40_regress.rs:156 | `tr_swarmGetStats((*tor).swarm_ptr())` | `tr_swarmGetStats(&*(*tor).swarm_ptr())` | item 8: GetStats takes `&tr_swarm` |
| peer_mgr_wishlist_test.rs:4155 | `tr_peerMgrAddPex(tor, ..)` | `tr_peerMgrAddPex(&*tor, ..)` (block stays) | item 4 |
| peer_mgr_wishlist_test.rs:4159, :4161 | `tr_swarmGetStats((*tor).swarm_ptr())` | `tr_swarmGetStats(&*(*tor).swarm_ptr())` | item 8 |
| rw15a_regress.rs:88 | `// SAFETY: tor is a live, started torrent ..` | removed | item 5: its block goes (a SAFETY line without unsafe) |
| rw15a_regress.rs:89 | `unsafe { tr_peerMgrGetNextRequests(tor, peer as *const dyn tr_peer__virtual, numwant) }` | `tr_peerMgrGetNextRequests(torr(tor), peer, numwant)` | item 5: safe form; else clippy `unused_unsafe` |
| rw15a_regress.rs:130 | `// SAFETY: a and b are live torrents ..` | removed | item 4: block goes |
| rw15a_regress.rs:131, :134 | `unsafe {` / `}` | removed | item 4: its only unsafe calls were the two AddPex calls; else `unused_unsafe` |
| rw15a_regress.rs:132, :133 | `EXPECT_EQ!(.., tr_peerMgrAddPex(a\|b, ..));` | same with `torr(a\|b)`, one indent level less | item 4 |
| rw15a_regress.rs:146 | `// SAFETY: as above.` | removed | item 4 |
| rw15a_regress.rs:147 | `unsafe { tr_peerMgrAddPex(a, ..) };` | `tr_peerMgrAddPex(torr(a), ..);` | item 4 (block goes) |
| rw15a_regress.rs:161 | `// SAFETY: b is still live.` | removed | item 4 |
| rw15a_regress.rs:162, :167 | `unsafe {` / `};` | removed | item 4: only unsafe call is the AddPex; else `unused_unsafe` |
| rw15a_regress.rs:163-166 | `EXPECT_EQ!(` `1usize,` `tr_peerMgrAddPex(b, ..)` `)` | the same statement with `torr(b)` and `);`, one indent level less (rustfmt layout) | item 4 |
| rw15a_regress.rs:183 | `// SAFETY: a is live.` | removed | item 4 |
| rw15a_regress.rs:184 | `unsafe { tr_peerMgrAddPex(a, ..) };` | `tr_peerMgrAddPex(torr(a), ..);` | item 4 (block goes) |
| rw15e_regress.rs:212, :213 | `tr_peerMgrAddPex(tor, ..)` | `tr_peerMgrAddPex(&*tor, ..)` (block stays) | item 4 |
| rw15f_regress.rs:33 (helper `add_pex`) | `unsafe { tr_peerMgrAddPex(tor, from, pex) }` | `unsafe { tr_peerMgrAddPex(&*tor, from, pex) }` (block stays) | item 4; no golden test line changes |
Exactly the design's sec. 7 table. No test removed, no assertion changed. Unchanged on purpose: rw15e_regress.rs:83 and
rw15f_regress.rs:24 (`reconnect_pulse` stays raw), every `peer_mgr_.ptr_` reader (item 9 -> RW-19),
peer_msgs_test.rs:65, :291, rw10_webseed_golden.rs:194, :418, bug72_regress.rs:55, webseed.rs `bug72_create` and
`test_core`, tools/difftest session_modes.rs:440 (`create(.., callback, data)` kept).

## 6. Homes of what is left (design sec. 6)
- RW-19: item 9 (`tr_session__peer_mgr_unique_ptr` holds `PeerMgrBox(NonNull)`, readers get `peer_mgr()`,
  tr_peerMgrFree becomes the Drop); `tr_swarm.manager` rest (:4759 on_torrent_started rechokeSoon, :2842
  on_torrent_doomed detach_swarm, :5209 PeerStats assert; AddPex blocklists raw read); the session receivers that keep
  `&mut tr_session` across manager calls (`addIncoming`, `addTorrent`); `tr_swarm.tor` and the pump path (unchanged).
- RW-27: `tr_torrent::add_pex(&mut self)` keeps `&mut tr_torrent` live across tr_peerMgrAddPex while the swarm reads the
  torrent through `tr_swarm.tor` (review r1 L3); becomes `&self` or goes with the announcer/resume callers.
