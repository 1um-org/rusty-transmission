# RW-19d reach: whole-session `&mut tr_session` without the session lock (A106, worker 106-A19d, read-only)

Code base: 15212a09. Branch A106-A19d starts at A106-RD19 96fe1d19, which is 15212a09 plus two docs commits and no code
change. All line numbers below are at 15212a09. Seed: RW-19c-wave2-design-review.md SF-2.

## 0. How the list was built
- `grep -rnE "&('[a-z_]+ )?mut tr_session\b" crates/`, excluding src/tests/ and comment lines. This gives the
  parameters, the `-> &mut tr_session` helpers and the function-pointer type at rpcimpl.rs:2215.
- `&mut self` methods on `tr_session`: a parser over every `impl tr_session` and `impl X for tr_session` block. It finds
  44, all in session.rs. No other file has an `impl tr_session`.
- `&mut *<session>` reborrows in production code: session.rs:4136; peer_io.rs:1070, 1303; tr_utp.rs:342, 410;
  peer_msgs.rs:3986; rpcimpl.rs:333.
- Callers: a name-match search for each function, then each production site's enclosing function, thread and lock,
  checked by hand. Matches on other types' methods with the same name were dropped, e.g. `tr_torrent::stats`,
  `tr_torrent::set_speed_limit`, `HandshakeMediator::torrents`, `SessionLoops::event_base`.
- This confirms SF-2's figures: 39 free functions in session.rs, 9 in other files, and 44 `&mut self` methods.

## 1. Facts the classes rest on
- **Session lock.** The session thread does not hold `session_mutex_` while it dispatches events, as in upstream.
  These sites take the lock (session.rs line numbers unless noted):
  - `tr_rpc_request_exec` (rpcimpl.rs:2377). It covers every RPC handler.
  - `setSettings__2` (5094), `initImpl_head` (4881) and `tr_torrent::init` (torrent.rs:5240, through `init_dirs_`).
  - `can_read_wrapper` (peer_io.rs:1510).
  - In peer_mgr.rs: the pulses (5711, 6112, 6277, 6432, 6904), `peer_callback_bt` (2438), 3018, `on_handshake_done`
    (4129), `add_incoming` (4302) and `tr_peerMgrGetPeers` (4658).
  - In torrent.rs: `stop_now` (4544), `tr_torrentRemoveInSessionThread` (4608), `freeTorrent` (4266) and
    `verify_by_id` (6286).
  - `clamp` (4036).
- **Curl thread (S4).**
  - `now` (web.rs:294) reads no session field after S4. At 15212a09 it still goes through MediatorRef into the inline
    `web_mediator_` field, which is session memory.
  - `clamp` (web.rs:338, then session.rs:4036-4044) takes the lock, then reads `torrents_.bandwidth_shares_` by field
    place.
  - `run` (web.rs:561) posts by address and reads no session memory.
  - Writers of `torrents_` hold the lock: `addTorrent` (8175) runs under `tr_torrent::init`'s lock, and `remove`
    (torrent.rs:4299) under `freeTorrent`'s lock (4266).
- **What follows for S4.** Any holder of the lock excludes `clamp`. A whole-session `&mut tr_session` that is live
  *without* the lock while a tagged (webseed) transfer runs is an aliasing overlap with `clamp`'s read of `torrents_`:
  - Under Stacked Borrows, it is a foreign read of a protected Unique.
  - Under Tree Borrows, the `&mut` stays Reserved. None of these unlocked paths writes `torrents_` bytes, so it is
    likely not UB there.
  - No byte-level race was found: every write of `torrents_` holds the lock.
  - At 15212a09 (before S4), every whole-session `&mut`, locked or not, also overlaps the curl thread's `now`, `clamp`
    and `run` read of `web_mediator_`. S4 removes that overlap.
- **Other concurrent parties.**
  - Daemon main thread:
    - `SessionRef::as_ref` builds a whole `&tr_session` for `tr_sessionSaveSettings` (daemon.rs:82, at shutdown while
      the session thread runs) and for `tr_ctorNew` (daemon.rs:334, 920).
    - `tr_torrentNew` from the watch dir (daemon.rs:359) runs `tr_torrent::init` on the daemon main thread, under the
      lock.
    - `raw_speed_on_session_thread` (daemon.rs:463-475) marshals to the session thread, so it is not a concurrent party.
  - C-API callers: any thread.
  - Tests: the test thread.

## 2. Per function: production callers, thread, lock, class
Key: S = session thread; L = under the session lock; noL = without it; C = curl `clamp`, a concurrent unlocked-side
reader. A class-4 entry is listed as well when the function is public C API.

### 2a. session.rs free functions taking `session: &mut tr_session` (39)
What each does first: nothing. There is no lock and no marshal. Three of them start with a `TR_ASSERT!` on the
direction or mode (4113, 5902/5935/5966, 7439/7463/7504/7538). The `&mut` is formed by the caller. None starts or stops
a timer, so BUG-98 does not apply to these 39.

| fn (def line) | production callers -> thread / lock | class |
|---|---|---|
| tr_sessionSetIncompleteFileNamingEnabled 5525 | rpcimpl.rs:2012 -> S / L | 1, 4 |
| tr_sessionSetPeerPortRandomOnStart 5683 | rpcimpl.rs:1975 -> S / L | 1, 4 |
| tr_sessionSetRatioLimited 5735 | rpcimpl.rs:2037 -> S / L | 1, 4 |
| tr_sessionSetRatioLimit 5745 | rpcimpl.rs:2031 -> S / L | 1, 4 |
| tr_sessionSetIdleLimited 5777 | rpcimpl.rs:1926 -> S / L | 1, 4 |
| tr_sessionSetIdleLimit 5787 | rpcimpl.rs:1920 -> S / L | 1, 4 |
| tr_sessionLimitSpeed 5935 | rpcimpl.rs:2070, 2082 -> S / L | 1, 4 |
| tr_sessionSetAltSpeed_KBps 5966 | rpcimpl.rs:1790, 1830 -> S / L | 1, 4 |
| tr_sessionSetPeerLimit 6167 | rpcimpl.rs:1955 -> S / L | 1, 4 |
| tr_sessionSetPeerLimitPerTorrent 6202 | rpcimpl.rs:1962 -> S / L | 1, 4 |
| tr_sessionSetPaused 6224 | rpcimpl.rs:2088 -> S / L | 1, 4 |
| tr_sessionSetDeleteSource 6247 | rpcimpl.rs:2096 -> S / L | 1, 4 |
| tr_sessionSetQueueSize 7504 | rpcimpl.rs:1907, 2050 -> S / L | 1, 4 |
| tr_sessionSetQueueEnabled 7538 | rpcimpl.rs:1900, 2043 -> S / L | 1, 4 |
| tr_sessionSetQueueStalledMinutes 7565 | rpcimpl.rs:2006 -> S / L | 1, 4 |
| tr_sessionSetQueueStalledEnabled 7578 | rpcimpl.rs:1999 -> S / L | 1, 4 |
| tr_sessionSetAntiBruteForceThreshold 7611 | rpcimpl.rs:1843 -> S / L | 1, 4 |
| tr_sessionSetAntiBruteForceEnabled 7635 | rpcimpl.rs:1836 -> S / L | 1, 4 |
| tr_sessionSetEncryption 4113 | none. The two matches at announcer_http.rs:1472/1486 are in `#[cfg(test)] mod uns03_golden` (1440). | 4 |
| tr_sessionSetDownloadDir 5471, tr_sessionSetIncompleteDir 5547, tr_sessionSetSpeedLimit_KBps 5902, tr_sessionSetAltSpeedFunc 6139, tr_sessionGetAllTorrents 6720, tr_sessionSetCompleteVerifyEnabled 6948, tr_blocklistSetURL 7205, tr_sessionSetRPCWhitelist 7334, tr_sessionSetRPCWhitelistEnabled 7355, tr_sessionSetRPCPassword 7375, tr_sessionSetRPCUsername 7396, tr_sessionSetRPCPasswordEnabled 7417, tr_sessionSetScriptEnabled 7439, tr_sessionSetScript 7463, tr_sessionSetQueueStartCallback 7826, tr_sessionSetRatioLimitHitCallback 7834, tr_sessionSetIdleLimitHitCallback 7842, tr_sessionSetMetadataCallback 7850, tr_sessionSetCompletenessCallback 7858, tr_sessionClearStats 7883 | none in production (tests only, sec. 4) | 4 |

The RPC path runs on the session thread: the evhttp callback calls rpc_server.rs:1575, then `tr_rpc_request_exec__2`,
then `tr_rpc_request_exec`. The lock guard taken at rpcimpl.rs:2377 lives through `tr_rpc_request_exec_impl` and the
sync handler, including `sessionSet`. The daemon calls none of the 39.

### 2b. Other files (9)
| fn (def) | production callers -> thread / lock | class |
|---|---|---|
| rpcimpl `session_mut` 331 (`-> &'a mut tr_session`) | 40 sites, all inside RPC handlers (rpcimpl.rs:339, 889, 1790 ... 2122, 2338) -> S / L | 1 |
| rpcimpl groupGet 1654, groupSet 1679, sessionStats 1705, sessionGet 2171, freeSpace 2182 | through `SyncFn::Session` at rpcimpl.rs:2338 (`f(session_mut(session), ..)`) -> S / L | 1 (5 fns) |
| net.rs tr_net_open_peer_socket 1776 | peer_io.rs:1070 (`new_outgoing`, reached from peer_mgr.rs:6853 `initiate_connection` in `make_new_peer_connections`) -> S / L (6904). peer_io.rs:1303 (`reconnect`, reached from handshake.rs:771/780 `handle_error`, then `on_error` at 748, then `call_error_callback` from try_read 1658, try_write 1442 and the uTP callbacks 2146, 2236) -> **S / noL**, concurrent with C | 3 |
| net.rs tr_netAccept 2045 | session.rs:4136 `onIncomingPeerConnection` (listener accept callback, `&mut *session`) -> **S / noL**, concurrent with C | 3 |
| tr_utp.rs restart_timer 285 | tr_utp.rs:410 (`tr_utp_init` in the init closure, session.rs:4581) -> S / L (initImpl guard). tr_utp.rs:342 (`timer_callback`, the uTP timer, closure at 404) -> **S / noL**, concurrent with C | 3 |

### 2c. `&mut self` methods on tr_session (44, session.rs)
| method (def) | production callers -> thread / lock | class |
|---|---|---|
| event_base 1614 | 5029 (`emplace_listener` <- `rebind_listener` 5217/5230 <- `setSettings__2`), 5294 (`setSettings__2`) -> S / L | 1 |
| torrents 1624 | rpcimpl.rs:339, 889, 1716 -> S / L. 6722 is the body of `tr_sessionGetAllTorrents`, which has no production caller. | 1 |
| setDownloadDir 1776, setIncompleteDir 1826, useScript 1864, setScript 1889, setBlocklistUrl 1964, set_reqq 2040, set_sequential_download 2060, deserialize_encryption_mode 2423, load_preferred_transports 2549 | rpcimpl.rs:1891, 1935, 2116, 2122, 1859, 2019, 2056, 1912, 1992 -> S / L. Also the bodies of the 2a C-API functions (5475, 5551, 7445, 7469, 7207). | 1 (9) |
| scriptEnabledFlag 2808, scriptFilename 2832 | only inside useScript (1866) and setScript (1891) | 1 (2) |
| useIncompleteDir__2 1850 | rpcimpl.rs:1942 -> S / L. Also 5577 in raw C-API `tr_sessionSetIncompleteDirEnabled` (no lock, no marshal, no production caller). | 1, 4 |
| set_blocklist_enabled_quiet 1932 | 5187 (`setSettings__2`) and rpcimpl.rs:1850 -> S / L. Also 7157 in raw C-API `tr_blocklistSetEnabled` (no lock, no marshal, no production caller). | 1, 4 |
| blocklist 1918 | 1936 (inside the above); peer_mgr.rs:4620 `is_peer_interesting` <- 4707 `tr_peerMgrGetPeers` (L 4658); 6529 `is_peer_candidate` <- 6779 `get_peer_candidates` <- 6915 `make_new_peer_connections` (L 6904) -> S / L | 1 |
| set_speed_limit 2672 | rpcimpl.rs:2064, 2076 -> S / L. Also 5904 (C-API body). | 1 |
| add_uploaded 2284 | peer_mgr.rs:2469 (`peer_callback_bt`, L 2438) -> S / L | 1 |
| add_downloaded 2293 | peer_mgr.rs:3179 `on_client_got_piece_data` <- 2479 (L 2438) and 3026 (L 3018) -> S / L | 1 |
| maybe_add_dht_node 2780 | peer_msgs.rs:3987 (`&mut *self.base.base.session` at 3986) in `on_dht_port`, reached from `process_peer_message` (3878) through the `can_read` callback (L, peer_io.rs:1510) -> S / L | 1 |
| refresh_c_str_copies 4991, swap_settings 5004, apply_peer_port 5012, emplace_listener 5028, drop_listeners 5039, apply_verify_and_bandwidth 5062 | only inside `setSettings__2` (5006, 5110, 5201, 5080, 5243, 5335), which holds L at 5094. `setSettings__2` is called on S through `setSettings` (4974), from initImpl (4580), the `tr_sessionSet` marshal (5365) and `set_in_session_thread` (5609/5618). | 1 (6) |
| verify_add 7681 | torrent.rs:6330 (`verify_by_id`, L 6286) -> S / L | 1 |
| initImpl_head 4879 | session.rs:4569, in the init closure on S. The `&mut self` is live from entry; the lock is taken inside (4881), after the `tr_sessionInit` caller drops its own guard. No concurrent accessor: the caller thread holds only the guard and then waits on `done_rx`, and the curl thread is idle (no torrent, no fetch yet). | 2 |
| getBandwidthGroup 7035 | rpcimpl.rs:1684 (groupSet) and 1127 (torrentSet -> torrent.rs:6994 `set_bandwidth_group`) -> S / L. Also: (a) 3560 `bandwidthGroupRead` on the `tr_sessionInit` caller thread (4542). **Corrected (BUG-101 H1, J3):** this is not "before anything is posted": the session thread is spawned, the timers are armed and the RPC start is posted before it (session.rs new_with_rpc_func 8407-8523), so it overlapped S; it did not hold the lock. It now runs in the init closure on S under the lock (session.639); see BUG-101-H1-note.md. (b) resume.rs:578/595 `load_group` -> torrent.rs:6994. This runs in `tr_torrent::init` under L, on the thread of the `tr_torrentNew` caller. In production that is the session thread (RPC torrent-add) or **the daemon main thread** (watch dir, daemon.rs:359). The daemon-main case is off S and overlaps S's unlocked whole-session `&mut` (2b/3 rows). It does not overlap C, because C takes L. | 3 |
| update_bandwidth 3666 | 2678 (inside set_speed_limit) and 5067/5068 (apply_verify_and_bandwidth) -> S / L. 5941/5969 are C-API bodies. 5866/5867 are in the `is_active_changed` closure, run through `run_in_session_thread` -> **S / noL** when the trigger is the alt-speed timer (`on_now_timer` 4620) or a C-API call (`tr_sessionUseAltSpeed*` 6000-6117, which writes the `alt_speeds_` field on the caller thread, then marshals). It is under L only when the trigger is RPC. Concurrent with C. | 3 |
| stats 2264 | 2286/2295/2304 (inside add_*) and rpcimpl.rs:1721/1722 -> S / L. 4864 `on_save_timer` (save timer, 8104) -> **S / noL**, concurrent with C. 6444 `closeImplPart2` -> S / noL. 7884 is a C-API body. | 3 |
| openFiles 2077 | 6447 `closeImplPart2` (6384) -> S / noL. During close the C-API caller is blocked on `closed_future`. Curl can still call clamp only when the close deadline expired with tagged transfers in flight (the `is_idle` check at 6425). | 3 (conditional) |
| verify_remove 7664 | torrent.rs:4572 (`stop_now`, L 4544), 4620 (L 4608) and 6298 (L 6286) -> S / L. torrent.rs:5421 `set_location_in_session_thread` (reached through `run_in_session_thread` from `set_location_by_id` 5549) -> **S / noL**, concurrent with C | 3 |
| setQueueStartCallback 2135, setIdleLimitHitCallback 2146, setRatioLimitHitCallback 2175, setMetadataCallback 2204, setTorrentCompletenessCallback 2233, setRpcWhitelist 7227, useRpcWhitelist 7239 | only the 2a C-API bodies (7827, 7843, 7835, 7851, 7859, 7338, 7359) | 4 only (7) |
| torrent_queue 1644, useAnnounceIP__2 2116, add_file_created 2302 | no caller. inout.rs:269 calls the stats field of another type. | none (3) |
| setDefaultTrackers 6962 | only session.rs:8280/8283 in `#[cfg(test)] mod bug14_tests`. Production uses `setDefaultTrackers__raw`. | tests only |

## 3. Classes and counts (production)
Functions are counted once each, by their worst production caller. Class 4 is counted separately because it overlaps
the others.

1. **Session thread only, under the lock: 51.**
   - 2a: 18 setters reached only through RPC (5683, 5735, 5745, 5777, 5787, 5935, 5966, 6167, 6202, 6224, 6247, 7504,
     7538, 7565, 7578, 7611, 7635, 5525).
   - 2b: 6 (`session_mut` and its 40 sites, plus the 5 RPC `SyncFn::Session` handlers).
   - 2c: 27 (event_base, torrents, the 9 RPC setters, scriptEnabledFlag, scriptFilename, useIncompleteDir__2,
     set_blocklist_enabled_quiet, blocklist, set_speed_limit, add_uploaded, add_downloaded, maybe_add_dht_node, the 6
     setSettings__2 helpers, verify_add).
2. **Session thread, no lock, but no concurrent accessor: 1.**
   - initImpl_head (4569/4881): the init caller holds only the guard, and curl and the daemon are idle.
   - Callers of this kind also exist in otherwise class-3 functions: getBandwidthGroup through bandwidthGroupRead
     (3560), was off S while S already ran timers and the RPC start (corrected, BUG-101 H1; now on S under the lock); restart_timer at tr_utp.rs:410 is under L.
3. **Reachable concurrently (a real overlap): 8.** The concurrent party is curl `clamp` unless noted.
   - net.rs:1776 tr_net_open_peer_socket, through peer_io.rs:1303 `reconnect` (handshake error path, S noL).
   - net.rs:2045 tr_netAccept, through session.rs:4136 (listener accept, S noL).
   - tr_utp.rs:285 restart_timer, through tr_utp.rs:342 (uTP timer, S noL).
   - update_bandwidth 3666, through 5866/5867 (`is_active_changed` closure, S noL).
   - stats 2264, through 4864 `on_save_timer` and 6444 close (S noL).
   - openFiles 2077, through 6447 close (S noL; only once the close deadline has expired).
   - verify_remove 7664, through torrent.rs:5421 `set_location_in_session_thread` (S noL).
   - getBandwidthGroup 7035, through resume.rs:595 and torrent.rs:6994 on the **daemon main thread** under L. The
     concurrent party is the session thread's unlocked whole-session `&mut` paths above, and in the other direction the
     daemon main thread's `&tr_session` in daemon.rs:82/334/920. This item does not touch C, which takes L.
   - **S4 contract dependence: yes.** Seven of these items (all except getBandwidthGroup) hold a protected
     whole-session `&mut` on the session thread without the lock while the curl thread may run `clamp`. S4's Sync text
     ("each sound concurrently with the session thread's reads") therefore holds only at the Tree Borrows / byte level:
     none of these paths writes the `torrents_` bytes. It does not hold under Stacked Borrows. This matches SF-2: the
     contract text should name the condition.
   - Adjacent, outside whole-session scope but direct for S4: session.rs:4799 `on_queue_timer` forms a field-place
     `&mut (*this).torrents_` (`get_next_queued_torrents`, 4654) on S without L. That is a Unique over the very table
     `clamp` reads. It only reads, so it is fine under Tree Borrows and an overlap under Stacked Borrows.
4. **C-API entry points: 21 with no production caller, plus 18 RPC-used, plus the raw-pointer wrappers that form the
   `&mut` inside.**
   - All 39 in 2a do nothing first: no lock and no marshal. The caller forms the `&mut`, unlike upstream's
     `tr_session*`, which makes nothing unique.
   - Raw C-API functions that form a whole-session `&mut` through a 2c method without lock or marshal:
     `tr_sessionSetIncompleteDirEnabled` 5571 (5577) and `tr_blocklistSetEnabled` 7148 (7157). Neither has a production
     caller.
   - The raw functions that marshal: `tr_sessionSet` 5345, `tr_sessionLoadTorrents` 6677 and `tr_sessionClose` 6476 run
     `run_in_session_thread` and wait. `tr_sessionUseAltSpeed*` write a field on the caller thread, then marshal.
   - The daemon calls only the raw or shared forms (daemon.rs:66-100, 455, 469 marshalled, 846). It calls none of the 48.
   - Not counted: 7 methods reached only from C-API bodies (2c "4 only"), 3 with no caller, and 1 test-only
     (setDefaultTrackers). Total 51 + 1 + 8 + 7 + 3 + 1 + 21 (2a, C-API only) = 92 = 39 + 9 + 44. The test helper `sess`
     (session.rs:8243) is outside the 92 (sec. 4).

## 4. Tests-only callers (test thread, no lock, unless noted)
- 2a functions:
  - session_test.rs: 100-367 and 703, 985, 1003-1019, 1139-1152 (the setters and the RPC username/password/whitelist,
    script, blocklist URL, queue stalled and anti-brute-force functions).
  - rw15f_regress.rs:241.
  - move_test.rs:134, 172, 289.
  - rename_test.rs:814.
  - rw18_regress.rs: 850, 873, 1231, 1244, 2144, 2172, 2319-2749 (completeness and metadata callbacks), 2362, 2370,
    2671, 2672.
  - bug86_regress.rs: 125-158, 853, 854, 867, 869.
  - rw15e_regress.rs: 281, 302, 377, 404.
  - rw19c_regress.rs:677-680 run on S through `rw19c_on_s`, without L. rw19c_regress.rs:687 runs on the test thread.
- `&mut self` methods:
  - open_files_test.rs:62-179 (`sess(..).openFiles()`).
  - bug36_regress.rs:180.
  - blocklist_test.rs:66.
  - session_test.rs:88-383, 775, 985.
  - rw15e_regress.rs:168, 350.
  - rename_test.rs:85 (fixture `session_mut`).
  - bug15a_regress.rs:182.
  - rw31d_conn_core.rs:130 (on S).
  - lpd_test.rs:219.
  - tr_lpd.rs:1602 (`#[test]` at 1558).
- Helpers: session.rs:8243 `sess` (`#[cfg(test)] mod bug14_tests` at 8187; 8 sites, 8261-8325);
  session_thread.rs:1160 (R1 test).
- RPC tests: rpc_test.rs:127 and rs06_rpcimpl_golden.rs:18 run `tr_rpc_request_exec__2` from the test thread. They
  take L at rpcimpl.rs:2377 but run off S, so the handlers' `session_mut` overlaps S's unlocked paths (SF-3).
