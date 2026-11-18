# COORD 21 handover (track A, wave A21, D-2700..D-2799), 2026-11-18

## State
No code changed. Branch A21 (worktree target/wt/A21) = port + wide-files list + this handover + D-2700, fast-forwarded onto `port`. target/sched/inflight-A.txt: nothing in flight. No locks held, no build dirs created. D-2700 used.

## Done
- handover/wide-files.md (copy of target/sched/wide-files.md): per wide unit the API change, the exact file list (definitions, call sites, tests), hot files and the blocking files. Counts: BUG-15b 20, BUG-31 27 (18 only "compiler-driven"), BUG-44 18, BUG-41 17, rest of BUG-50b 35 (30 only for SHIM-B9 `as &dyn Display` casts), RW-01 52. Grep-derived; not compiled.
- BUG-43b leftovers checked: all blocked (see D-2700).

## Next
- Recommended (handover/wide-files.md "Overlap and grouping"): BUG-15b with BUG-41 on two tracks, after BUG-15b commits its announcer_udp.rs hunk; then BUG-31, BUG-44, the rest of BUG-50b and RW-01, each alone. Running two wide units at once needs an OWNER ruling (RULEBOOK-OPS "Worker models": wide units run alone).
- Blocking files per unit (B = TB17 in flight, C = C20):
  - BUG-15b: torrent.rs, verify.rs, announcer_udp.rs, peer_io.rs (B); port_forwarding_upnp.rs (C).
  - BUG-31: makemeta.rs, peer_msgs.rs, peer_mgr.rs, torrent_queue.rs (B).
  - BUG-44: inout.rs, blocklist.rs, watchdir_inotify.rs, peer_mgr.rs (B).
  - BUG-41: blocklist.rs, announcer_udp.rs, peer_msgs.rs, peer_socket.rs, peer_mgr.rs (B).
  - BUG-50b rest: torrent.rs, inout.rs, open_files.rs, makemeta.rs, blocklist.rs, watchdir.rs, watchdir_inotify.rs, announcer_udp.rs, peer_io.rs (B); port_forwarding_upnp.rs, port_forwarding.rs (C).
  - RW-01: 14 B files (torrent.rs, file_posix.rs, inout.rs, open_files.rs, makemeta.rs, blocklist.rs, watchdir.rs, watchdir_inotify.rs, announcer_udp.rs, torrent_queue.rs, tests torrent_magnet/file/watchdir/torrent_queue).
  - BUG-43b utils_ev: peer_io.rs:1152,1155,1186,1188 (`reset`). Full caller list: session.rs, tr_lpd.rs, session_thread.rs, timer_ev.rs, rpc_server.rs, tr_udp.rs, tests/announcer_udp_test.rs, tests/timer_test.rs, peer_io.rs. Several `new(null_mut())` sites can become `Default::default()` to limit unsafe growth.
- Once TB17 and C20 integrate, BUG-15b is first (D-641). Re-check the list with `cargo check` at start; track B's "Never" line (rpcimpl.rs, rpc_server.rs, utils.rs) was not counted as in flight.
- Worker toolkit for track A wide units: target/sched/a21-toolkit.md (heavy slots heavyA1/heavyA2, logs inside the worktree, rsync seeding).

## Gotchas
- Wide units touch rpcimpl.rs (BUG-15b: SessionGetter/Setter boxes are not Send+Sync), session.rs and tests/test_fixtures.rs: confirm no track holds them before writing inflight-A.txt.
- coord-19 gotchas still apply (rsync not cp -c, `//|` lines, SAFETY line above every unsafe, miri tsv files).
