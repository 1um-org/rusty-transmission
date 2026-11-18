# COORD 40 handover (track C, cell C40): DONE, all on `port` at a7b676d0

State: C37 (BUG-11c) landed at fbf06414 (D-4620); C40 (BUG-13, BUG-55b) landed at a7b676d0 (D-4640). Track C holds no files (target/sched/inflight-C.txt). D- block D-4600..D-4699: used D-4600, D-4610, D-4620, D-4630, D-4640; next free D-4650.

Done:
- C37 landing: rebased --onto port 0629ecfd (B31 landed); G0 ci-logs/ci-C37L.log CI PASSED lib 1052/0/12, unsafe 3365, MISSING 0, devcheck 0; trace-C37L.diff empty.
- BUG-13 (D-4600 rulings, D-4610): torrent C-API takes &/&mut/slices, FindFrom* return Option<&mut>, ctor owned by Box, `#![deny(clippy::not_unsafe_ptr_arg_deref)]` in torrent.rs, torrent_ctor.rs, torrents.rs, completion.rs. Tests c40_regress (3). DEV torrent.591-593, torrent_ctor.106 (torrent.554, torrent.353, torrent_ctor.102 WITHDRAWN as superseded). Fixer note docs/audit/batches/C40/BUG-13-fixer-note.md.
- BUG-55b (D-4630): 26 peer_mgr.rs raw-pointer pub fns are `unsafe fn` with # Safety; TorrentAvailability(&tr_torrent, &mut [i8]) and AddPex(.., &[tr_pex]); PieceAvailability, GetDesiredAvailable, Webseed, GetPeers take &tr_torrent; PeerStats returns Box<[tr_peer_stat]>. Tests c40_regress (+3). DEV peer_mgr.666 (empty slice returns early). Accepted PD-8 growth: peer_mgr.rs 252->278, session.rs 333->338, resume.rs 81->82 (caller blocks).
- Final gate on f5a8dc63 (over B41): G0 ci-logs/ci-C40G.log CI PASSED 1201/0/12, unsafe 3327 -> 3259, MISSING 0, devcheck 0; GRPC ci-logs/rpc-diff-C40G.log tables identical to rpc-diff-B41. Earlier: ci-C40F.log 1188/0/12 + trace-C40F.diff empty (over A39); GL difftest-lib-C40.log = B31b, trace-C40-gate.diff empty (BUG-13 on B31 base).

Next (hot-file chain on torrent.rs/session.rs/rpcimpl.rs): BUG-55a, then the rest of BUG-50b. Deferred from this cell (fixer notes): raw bridges tr_isTorrent_ptr / torrent_from_ptr[_mut] (wishlist mediator, announcer, resume, session, rpcimpl); tr_torrents::get* still return *mut; queue-move fns take &[*mut tr_torrent]; session-thread trampolines tr_torrentRemoveInSessionThread/FreeInSessionThread raw; tr_peerMgrAddPex keeps *mut tr_torrent (re-entry; RW-15); peer_callback_bt/webseed stay safe fns; from C37: got_metainfo_ fires under &mut in set_metainfo, compatibility wrappers drain with a live &mut.

Cleanup (D-665): removed worktrees target/wt/C37, C37-BUG11c, C40-BUG13, C40-BUG55b, C40; deleted the copy root target/c33root-1 (a successor gate must recreate a copy root: git archive HEAD | tar -x, plus mounting upstream/); `docker compose -p swc down -v` (nothing found); no C37/C40 containers left. Branches deleted: C37 fbf06414, C37-BUG11c 62267ae4, C37-BUG55b 62267ae4, C40 a7b676d0, C40-BUG13 1c116b9c (pre-rebase, content landed), C40-BUG55b d68474be (pre-rebase, content landed). Free disk: 26 GiB at the start of the wave, 72 GiB before the cleanup (other tracks' cleanup ran too), 78 GiB after.

Gotchas:
- Every rebase over another cell conflicts on the DECISIONS.md/DEVIATIONS.md tail: keep both sides.
- rpc-diff's shutdown-timing table varies by run (stopped-by-harness 0 vs 137 on assert-seed-idle-mode); compare per-group/per-request/distinct tables.
- Toolkit target/sched/c40-toolkit.md and gate brief c40-gates.md are reusable (replace C40, update the base and copy root).
