# COORD 52 handover (track A, cell A52, D-5800..D-5899), 2026-11-18

## State
- Cell A52 INTEGRATED: `port` fast-forwarded de924c16 -> 41fd2c6e (6 commits), gate logs + D-5890 in 59377972. Records D-5800..D-5802, D-5890. Next free D-5891.
- Final gates (D-5890): G0 ci-logs/ci-A52r.log 1274/0/12 summed (ci-C49r5 1268/0/12), MISSING 0, devcheck 0, unsafe 3331 -> 3281 (none grew); GPe difftest-peer-A52r.log = C49f; GS 15/15 gs-A52r-summary.log; GM peer tests SB+TB no UB (round 1, gm-A52-peer-*.log, gm-A52-peer_socket-*.log). No docker-ci.
- Cleanup: worktrees A52-UNS09, A52-PORT01 removed; no copy roots, containers, images or swa resources left. Branches deleted (content on port, rebased ids differ): A52-UNS09 41fd2c6e, A52-PORT01 30202458, A52 05887daa (temporary assembly ref). Free disk 111 GiB at start, 121 GiB after cleanup. inflight-A.txt cleared. Briefs kept: target/sched/a52-toolkit.md, a52-gates.md.

## Done (notes docs/audit/batches/A52/*.md)
- UNS-09a (D-5800): peer_socket Handle enum {None, Tcp, Utp} with Drop, Result try_read/try_write (peer_socket 14 -> 2); peer_io 52 -> 45. Review fix-up: new() keeps Box::into_raw/from_raw so the pointer registered with libevent/libutp keeps provenance (Stacked Borrows); [deviation: peer_io.122] tag restored.
- UNS-09b (D-5801), partial: peer_msgs compact codecs on slices, CStr::from_bytes_until_nul, tr_variantDictGet slices (84 -> 72); tests on UnixStream::pair and safe hash helper (handshake_test 26 -> 11, peer_msgs_test 12 -> 8).
- PORT-01 free rows (D-5802): posix_fallocate64, statvfs64, u64 mime sums, TorrentFile::new(u64); 2 tests (> 4 GiB sums, 5 GiB sparse file).

## Next
- UNS-09a/b leftovers (raw, re-entrancy): *mut tr_peerIo fns (try_read/try_write/did_write/can_read wrappers, on_utp_*, flush callback), unique_lock(session) sites, tor_/io_/session back-pointers and raw-receiver unsafe fn in peer_msgs, pex timer this_ptr, new_cyclic constructors (address registered before sharing) -> RW-12/13a/13b and RW-14/15 peer rewrites. Deferred for held files: tr_variantDictFind*/AddDict signatures (variant.rs), tr_peerMgrAddPex/GetNextRequests raw tor (peer_mgr.rs).
- PORT-01 open rows: web.rs/remote.rs curl setopt (RW-09, RW-24), blocklist.rs (after UNS-14), shim/fmt.rs (after UNS-03; BUG-50b rest is now done by C49).
- schedule-3 rows for UNS-09a/b and PORT-01 not edited by this cell (docs COORD).

## Gotchas
- Miri cannot see a close done by native libevent (evutil_closesocket under -Zmiri-native-lib): socketpair reads then deadlock. Tests that check close through tr_net_close_socket carry cfg_attr(miri, ignore).
- RpcTest_Rw23PortChangeRestartsTheListener failed once in G0 (left == right == 41341 at rpc_test.rs:2059), passed on re-run: a flake candidate (ci-logs/ci-A52b-try1.log).
- The harness moves long foreground calls to the background after ~180 s; workers polled to completion. Haiku paperwork added a Co-Authored-By line from the attribution reminder: check and amend paperwork commits.
- port moved twice during the cell (B51+C49 code, then C55 logs): one G0+GPe+GS re-run, then a logs-only rebase.
